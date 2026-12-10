//! tessellix TUI + CLI.
//!
//! Usage:
//!   tess-tui                       run the TUI
//!   tess-tui list                  list available tilings
//!   tess-tui export --tiling ID    write an SVG of the tiling
//!     --width N --height N --out FILE --scale F --rotation DEG --mode MODE
//!     [--center X,Y]               center the view at world (X, Y)
//!                                  (default: origin; finite values)
//!     [--param ID=VALUE ...]       set a tiling parameter (see `list`)
//!     [--strapwork DEG]            overlay the Hankin PIC strapwork walls
//!                                  at contact angle DEG on the tiling
//!     [--deform NAME PARAMS...]    Islamic parquet deformation (diss.
//!                                  §3.4.1): the contact angle varies as a
//!                                  function of point. NAME is one of
//!                                  linear | radial | sine with a fixed
//!                                  parameter list:
//!                                    linear a b x0 x1   ramp along x: angle
//!                                      a at x0 → b at x1
//!                                    radial a b cx cy r0 r1   ramp along
//!                                      distance from centre (cx, cy):
//!                                      a at r0 → b at r1
//!                                    sine mid amp k   oscillation along
//!                                      x: mid + amp·sin(k·x)
//!                                  REPLACES --strapwork (mutually
//!                                  exclusive). Walls are clamped to the
//!                                  substrate's validated δ-envelope
//!                                  (nearest closed angle — see
//!                                  tess-tilings `envelope_for`); params
//!                                  whose range cannot ever intersect the
//!                                  envelope are a named error, not a
//!                                  silent clamp.
//!     [--decoration STYLE]         render a Kaplan §3.7 decoration style
//!                                  over the strapwork walls instead of the
//!                                  tiling itself: fill | outline |
//!                                  interlace | outline-interlace.
//!                                  Requires --strapwork; --mode is
//!                                  ignored (the decoration paints paper
//!                                  + pattern only). Styles whose wall-map
//!                                  preconditions the contact angle does
//!                                  not meet (Kaplan §3.7.1/§3.7.3) fail
//!                                  with an honest error naming the angle
//!                                  regime — classic contact angles close
//!                                  the weave, generic ones do not.
//!     [--band-w W]                 band width in world units for the
//!                                  decoration (default 0.1 at scale 1)
//!     [--motif NAME]               §22e motif record layer: fuse the motif's
//!                                  monster medallion figure at every tiling
//!                                  vertex into the strapwork wall map —
//!                                  22e = the {16/8} hexadecagon monster on
//!                                  ammann-beenker plus the {10/2} decagon
//!                                  monster on penrose, inflated so the
//!                                  medallions meet at the tile-edge
//!                                  midpoints; aa = the Kepler Aa (diss
//!                                  §3.10.2) five-rhomb C5 rosette on
//!                                  penrose, figure-only pentacle-ring
//!                                  default. Requires --strapwork DEG;
//!                                  mutually exclusive with
//!                                  --medallion-weave (both select the
//!                                  medallion third layer); refused with
//!                                  --deform (the fuse needs a constant
//!                                  contact angle) and with --dual-overlay.
//!                                  Unknown motif names and non-carrier
//!                                  tilings are named refusals.
//!     [--highlight-supertiles]     outline supertile-member tiles
//!                                  (substitution level > 0) at 2× the
//!                                  tile-border stroke, so the
//!                                  substitution hierarchy reads as
//!                                  heavier grout. A byte-for-byte no-op
//!                                  on flat tilings (all level 0).
//!                                  Mutually exclusive with --decoration
//!                                  (the decoration replaces the tiling
//!                                  render).
//!     [--mirror]                   mirror-image (enantiomorph) export:
//!                                  every emitted tile vertex and strapwork
//!                                  wall endpoint is reflected about the
//!                                  frame center (x → 2·cx − x, y unchanged)
//!                                  BEFORE path stringification — the pattern
//!                                  mirrored, never an SVG transform.
//!                                  Composes with --strapwork / --deform /
//!                                  --medallion-weave / --highlight-supertiles.
//!                                  Mutually exclusive with --decoration
//!                                  (the decoration replaces the tiling render).
//!     [--dual-overlay]           overlay the card's centroid dual in the
//!                                  same frame: two named groups
//!                                  (<g id="primal"> then <g id="dual">),
//!                                  sharing the scaffolding.
//!                                  Available for the 31 LatticeTiling
//!                                  cards (the Laves, dual-and-regular
//!                                  set) and all 81 isohedral cards;
//!                                  everything else is a named refusal.
//!                                  Composes with
//!                                  --strapwork / --deform / --mirror /
//!                                  --highlight-supertiles. Mutually
//!                                  exclusive with --decoration and with
//!                                  --medallion-weave (the weave fuses the
//!                                  medallion layer into the wall map, which
//!                                  the two-group overlay does not support).
//!                                  Self-dual "square" is not an error: a
//!                                  render-level note is emitted and the SVG
//!                                  is still written.
//!     [--symmetry-overlay]         overlay the certified wallpaper-group
//!                                  symmetry elements of a periodic
//!                                  tiling: the unit cell, rotation
//!                                  centers, mirror lines and glide axes.
//!                                  A byte-for-byte no-op on aperiodic
//!                                  (non-periodic) tilings. Mutually
//!                                  exclusive with --decoration (the
//!                                  decoration replaces the tiling render).
//!     [--vertex-orbits]            dot the two vertex-figure-class
//!                                  orbits of a 2-uniform tiling in two
//!                                  distinguishable accent colours (pink /
//!                                  lime): a small filled dot at every
//!                                  complete vertex, coloured by the
//!                                  cyclic vertex figure (the semicolon
//!                                  pair in the card's vertex_config, e.g.
//!                                  3⁶ and 3².6²). Pure geometry — derived
//!                                  from the emitted tiles, no registry or
//!                                  symmetry data. A byte-for-byte no-op
//!                                  when the complete vertices do not
//!                                  split into exactly two classes.
//!                                  Composes with --mirror /
//!                                  --highlight-supertiles /
//!                                  --symmetry-overlay. Mutually exclusive
//!                                  with --decoration (the decoration
//!                                  replaces the tiling render) and with
//!                                  --dual-overlay (the dual frame's
//!                                  vertices are the primal's face
//!                                  centers, so the primal's orbit dots do
//!                                  not track the dual's geometry).
//!     [--highlight-reflected]      fill reflected tiles in the lightened
//!                                  accent of their own mode colour (each
//!                                  class stays distinguishable inside the
//!                                  highlighted subset). The hat card emits
//!                                  one reflected hat per cluster (the H1
//!                                  role), so its view highlights genuinely
//!                                  flipped hats; for every other card the
//!                                  flag first becomes visible combined with
//!                                  --mirror (which flips tile chirality —
//!                                  the enantiomorph's highlights are the
//!                                  mirrored tiles). A byte-for-byte no-op
//!                                  on an all-canonical view. Mutually
//!                                  exclusive with --decoration (the
//!                                  decoration replaces the tiling render).
//!     [--large-tile-outline]       accent-outline the large tile of an
//!                                  aperiodic family card — hat and spectre
//!                                  are monohedral (every tile outlined),
//!                                  the turtle card outlines its turtle
//!                                  cells (not the Mystic Sigma's companion
//!                                  hat) — in a vivid orange stroke at 2×
//!                                  the tile-border weight, appended as one
//!                                  marked group after the tile borders.
//!                                  A byte-for-byte no-op on cards without
//!                                  an aperiodic family tag. Mutually
//!                                  exclusive with --decoration (the
//!                                  decoration replaces the tiling render).
//!     [--tile-marks]               per-tile identity overlay for the
//!                                  isohedral (IH) cards — the "copies
//!                                  map": one aspect-class glyph per copy
//!                                  (a star of aspect + 1 rays along the
//!                                  copy's own aspect frame) and one arrow
//!                                  per edge pointing at the copy across
//!                                  it, in a marked group between the walls
//!                                  and the symmetry overlay. Built from
//!                                  the same pinned type record the
//!                                  generator ran on. A byte-for-byte
//!                                  no-op on every other card. Mutually
//!                                  exclusive with --decoration (the
//!                                  decoration replaces the tiling render)
//!                                  and --dual-overlay (the marks name the
//!                                  copies of one single-tiling render).
//!     [--prototile-insets]       prototile-inset overlay for the 14 shaped
//!                                  Nonperiodic cards — inside each parent
//!                                  tile, draw the substitution children the
//!                                  card's own children()/child-table
//!                                  encodes at child scale, in a violet
//!                                  stroke at 0.6× the base tile-border
//!                                  weight, appended as one marked group
//!                                  (data-prototile-insets="true") after the
//!                                  marks group; each path carries
//!                                  data-parent + data-proto. The 4
//!                                  degenerate cards (domino,
//!                                  period-doubling, period-tripling,
//!                                  thue-morse) and every non-shape card emit
//!                                  nothing. A byte-for-byte no-op when the
//!                                  flag is off and on any card without a
//!                                  shaped dissection. Mutually exclusive
//!                                  with --decoration (the decoration
//!                                  replaces the tiling render) and
//!                                  --dual-overlay (the two-group overlay
//!                                  render would silently drop the insets).
//!     [--strap-lines]             the strap-line render style (user ruling
//!                                  2026-12-04): the face boundaries are
//!                                  stroked as THIN pen lines — the base
//!                                  tile-border stroke × 0.3, ink unchanged —
//!                                  instead of the heavy grout border, with
//!                                  the fills exactly as --mode picks them
//!                                  (classic-Hankin linework over the
//!                                  color-mode polygons). Composes with
//!                                  --tile-marks / --prototile-insets /
//!                                  --symmetry-overlay / --vertex-orbits /
//!                                  --mirror / --strapwork; mutually
//!                                  exclusive with --decoration and
//!                                  --strapwork-bands (both replace the
//!                                  tiling render) and --dual-overlay.
//!                                  Byte-identical when absent.
//!   tess-tui explore --tiling ID  deterministic δ/θ sweep + leaderboard
//!     (docs/briefs/pic-explorer.md). Emits a JSON leaderboard plus an
//!     optional CSV and a top-K SVG gallery.
//!     [--out FILE] [--csv FILE] [--gallery DIR] [--top-k N]
//!     (default: prints the JSON leaderboard to stdout; --top-k defaults
//!     to 10)
//!   tess-tui warm                render every tiling's canonical preview
//!     into the disk store (previews/ — the L2 thumbnail tier) so TUI
//!     browse/pane cards serve from cache instead of live generation.
//!     [--force] [--only ID] [--json]
//!

mod app_ui;
mod experimental;
mod raster;
mod thumb;

use tess_core::geometry::Vec2;
use tess_core::Tiling;
use tess_core::params::{ParamKind, ParamValue};
use tess_core::strapwork::{BuiltInProfile, Decoration, snap_to_envelope};
use tess_core::view::ColorMode;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result: Result<(), String> = match args.first().map(String::as_str) {
        None => app_ui::run().map_err(|e| e.to_string()),
        Some("list") => list(),
        Some("warm") => warm(&args[1..]),
        Some("export") => export(&args[1..]),
        Some("explore") => explore(&args[1..]),
        Some("theta") => theta(&args[1..]),
        Some(other) => Err(format!(
            "unknown command: {other}\nusage: tess-tui [list | warm ... | export ... | explore ... | theta ...]"
        )),
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn list() -> Result<(), String> {
    let registry = tess_tilings::registry();
    let tilings: Vec<&dyn tess_core::Tiling> = registry.iter().collect();
    let idw = tilings.iter().map(|t| t.id().len()).max().unwrap_or(0);
    for t in &tilings {
        println!("{:<idw$} {:<18} {}", t.id(), t.name(), t.description());
    }
    Ok(())
}

/// `tess-tui warm`: render the canonical preview raster for every
/// registry tiling's default card and check it into the disk store
/// (the L2 tier — see `tess_core::previews`). Writers: `warm` itself
/// and the GUI's worker-pool self-heal (default-mode cards only —
/// `warm`'s orphan prune keeps the store exactly the default-mode
/// set), so `previews/` stays the warm output plus any self-healed
/// rows, with orphans pruned after every full pass.
///
/// Flags:
/// - `--force` — re-render and overwrite even when the store already
///   validates the card's preview (default: skip).
/// - `--only ID` — restrict to one tiling id (errors on unknown ids)
///   and SKIP the old-key prune (an incomplete expected set would
///   delete every other card's files).
/// - `--json` — machine-readable summary (same data as the TSV).
/// - `--cap-secs S` — override the per-card wall-time exclusion cap
///   (default [`thumb::WARM_CARD_CAP_SECS`] = 30.0 s). A quiet-box
///   warm (e.g. a machine idle overnight) can afford a higher cap to
///   include the known load-capped cards; must be a positive finite
///   number.
///
/// Per card: defaults → effective preview params → params key →
/// default color mode's preview mode; a store hit (validating load —
/// keyed on the render law, so a stale-law file is always a miss)
/// skips the render unless `--force`; a render exceeding the cap
/// (the flag override or [`thumb::WARM_CARD_CAP_SECS`]) wall time is
/// EXCLUDED (never stored — an over-cap card would stall every future
/// L2 miss for all consumers) and listed in the summary.
///
/// After the full-registry pass, every PNG not named by the *current*
/// key is pruned (stale-key orphans left behind by a render-law
/// change — see `tess_core::previews::params_segment`), so the store
/// stays exactly the warm output.
fn warm(args: &[String]) -> Result<(), String> {
    let mut force = false;
    let mut only: Option<String> = None;
    let mut json = false;
    let mut cap_secs: Option<f64> = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--force" => force = true,
            "--only" => {
                only = Some(it.next().ok_or("--only requires a tiling id")?.clone());
            }
            "--json" => json = true,
            "--cap-secs" => {
                let raw = it.next().ok_or("--cap-secs requires a value")?;
                let v: f64 = raw
                    .parse()
                    .map_err(|_| format!("warm: --cap-secs: {raw} is not a number"))?;
                if !(v > 0.0 && v.is_finite()) {
                    return Err(format!(
                        "warm: --cap-secs must be a positive finite number (got {v})"
                    ));
                }
                cap_secs = Some(v);
            }
            other => {
                return Err(format!(
                    "warm: unknown flag {other}\nusage: tess-tui warm [--force] [--only ID] [--cap-secs S] [--json]"
                ))
            }
        }
    }
    // Per-card exclusion cap: the flag override (validated above) or
    // the library default.
    let cap = cap_secs.unwrap_or(thumb::WARM_CARD_CAP_SECS);
    let store = tess_core::previews::PreviewStore::resolve()
        .ok_or("warm: no preview store location resolves (set TESS_PREVIEWS_DIR)")?;
    let registry = tess_tilings::registry();
    #[derive(Default)]
    struct Row {
        id: String,
        segment: String,
        mode: String,
        tiles: usize,
        seconds: f64,
        status: &'static str,
        file: String,
    }
    let mut rows: Vec<Row> = Vec::new();
    let t_all = std::time::Instant::now();
    for t in registry.iter() {
        if only.as_deref().is_some_and(|id| id != t.id()) {
            continue;
        }
        let defaults = tess_core::params::ParamSet::default_for(t.params());
        let effective = thumb::preview_params(&defaults, t.id());
        let key = thumb::params_key(t.params(), &effective);
        let mode = t.default_color_mode().preview_mode();
        let file = store
            .path_for(t.id(), &key, mode)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut row = Row {
            id: t.id().to_string(),
            segment: tess_core::previews::params_segment(&key),
            mode: mode.label().to_string(),
            tiles: 0,
            seconds: 0.0,
            status: "skipped",
            file,
        };
        if !force && store.load(t.id(), &key, mode).is_some() {
            rows.push(row);
            continue;
        }
        let t0 = std::time::Instant::now();
        let render = tess_core::previews::render_canonical(t, &effective, &defaults, mode);
        row.seconds = t0.elapsed().as_secs_f64();
        row.tiles = render.tiles;
        if row.seconds > cap {
            row.status = "excluded";
            rows.push(row);
            continue;
        }
        store
            .store_render(t.id(), &key, mode, &render)
            .map_err(|e| format!("warm {}: store failed: {e}", t.id()))?;
        row.status = "rendered";
        rows.push(row);
    }
    if let Some(id) = &only {
        if rows.is_empty() {
            return Err(format!("warm: unknown tiling {id}"));
        }
    }
    // Full-registry pass: prune stale-key orphans (files left behind by
    // a render-law change — see tess_core::previews::params_segment).
    // The --only path skips this: its expected set would be incomplete
    // and would delete every other card's files.
    let mut pruned = 0usize;
    if only.is_none() {
        let expected: Vec<std::path::PathBuf> = registry
            .iter()
            .map(|t| {
                let defaults = tess_core::params::ParamSet::default_for(t.params());
                let effective = thumb::preview_params(&defaults, t.id());
                let key = thumb::params_key(t.params(), &effective);
                let mode = t.default_color_mode().preview_mode();
                store.path_for(t.id(), &key, mode)
            })
            .collect();
        pruned = store.prune_orphans(&expected).map_err(|e| {
            format!("warm: orphan prune failed: {e}")
        })?;
    }
    let total_secs = t_all.elapsed().as_secs_f64();
    let (mut rendered, mut skipped, mut excluded, mut failed) = (0usize, 0usize, 0usize, 0usize);
    for r in &rows {
        match r.status {
            "rendered" => rendered += 1,
            "skipped" => skipped += 1,
            "excluded" => excluded += 1,
            _ => failed += 1,
        }
    }
    if json {
        let cards: Vec<String> = rows
            .iter()
            .map(|r| {
                format!(
                    r#"{{"id":{:?},"params":{:?},"mode":{:?},"tiles":{},"seconds":{:.2},"status":{:?},"file":{:?}}}"#,
                    r.id, r.segment, r.mode, r.tiles, r.seconds, r.status, r.file
                )
            })
            .collect();
        println!(
            r#"{{"store":{:?},"rendered":{},"skipped":{},"excluded":{},"failed":{},"seconds":{:.2},"pruned":{},"cards":[{}]}}"#,
            store.dir().display().to_string(),
            rendered,
            skipped,
            excluded,
            failed,
            total_secs,
            pruned,
            cards.join(",")
        );
        return Ok(());
    }
    for r in &rows {
        println!(
            "{}\t{}\t{}\t{}\t{:.2}\t{}\t{}",
            r.id, r.segment, r.mode, r.tiles, r.seconds, r.status, r.file
        );
    }
    println!(
        "# warm: {} rendered, {} skipped (valid store hit), {} excluded (>{}s), {} failed — {:.1}s total, {} stale-key file(s) pruned, store {}",
        rendered,
        skipped,
        excluded,
        cap as u64,
        failed,
        total_secs,
        pruned,
        store.dir().display()
    );
    Ok(())
}

#[derive(Debug)]
struct ExportArgs {
    tiling: String,
    /// `--abs CARD_ID`: render an absolute-geometry card from the
    /// `tess_core::abs` registry instead of a tiling (design S4; argument
    /// parse only at L1 — the route calls `render_svg_abs` with the card's
    /// exact wire bbox and the fixed default paint constant, ODM-3).
    /// Carries only `--out`; every other export flag is a named refusal.
    abs_card: Option<String>,
    width: u32,
    height: u32,
    out: String,
    /// `--scale` as passed on the CLI; `None` = flag absent (the export
    /// then resolves the tiling's declared default scale via the same
    /// `ParamSet::default_for(specs)` path the GUI uses — never a hardcoded
    /// 1.0). Explicit wins: `Some(v)` is used verbatim.
    scale: Option<f64>,
    rotation: f64,
    mode: ColorMode,
    params: Vec<(String, String)>,
    strapwork: Option<f64>,
    deform: Option<BuiltInProfile>,
    decoration: Option<Decoration>,
    band_w: f64,
    medallion_weave: bool,
    motif: Option<String>,
    /// `--interstitial-weave VALUE`: the declared interstitial
    /// secondary layer (islamic expansion, phase 1) — a *chosen*,
    /// parameterized figure on the card's interstice tiles, fused into
    /// the same medallion layer as the primary record. VALUE is
    /// `plain:<deg>` (the generic wall layer re-fired at `deg` on the
    /// interstice tiles only) or `star:<deg>` (the per-interstice
    /// 6-point Hankin star at `deg`); it is never inferred from
    /// `--strapwork`. Requires `--medallion-weave` and `--strapwork
    /// DEG`; mutually exclusive with `--motif`; refused with
    /// `--deform` and `--dual-overlay`; `plain:<deg>` with `deg` equal
    /// to the `--strapwork` angle is a named refusal (it would be
    /// byte-identical to the implicit generic interstice layer — the
    /// no-op trap). Flag absent = byte-identical to the pre-phase-1
    /// base.
    interstitial_weave: Option<tess_tilings::medallion::weave::InterstitialSel>,
    center: Option<(f64, f64)>,
    highlight_supertiles: bool,
    mirror: bool,
    dual_overlay: bool,
    symmetry_overlay: bool,
    vertex_orbits: bool,
    /// `--highlight-reflected`: fill reflected tiles (the hat card's H1
    /// cluster hats, or any tile flipped by `--mirror`) in the lightened
    /// accent of their own mode color. Landing B.
    highlight_reflected: bool,
    /// `--large-tile-outline`: accent-outline the large tile of each
    /// aperiodic family card (hat/spectre: every tile; turtle: the turtle
    /// cells). Landing B.
    large_tile_outline: bool,
    /// `--tile-marks`: per-tile identity overlay for isohedral cards (C4) —
    /// an aspect-class glyph on every copy plus an edge-pair arrow per edge
    /// naming the copy across it. Built through `Tiling::tile_marks`, so
    /// only the families that own a copy-identity model (the IH cards)
    /// draw anything; any other card renders byte-identical.
    tile_marks: bool,
    /// `--prototile-insets`: prototile-inset overlay for the 14 shaped
    /// Nonperiodic cards (D4) — inside each parent tile, the outlines of
    /// the substitution children its `children()`/child-table encodes, in
    /// violet at 0.6× the base tile-border stroke, as one group
    /// (`data-prototile-insets="true"`, `data-parent`/`data-proto` per
    /// path) after the marks group. Degenerate cards (no child table)
    /// emit nothing; byte-identical to the C4 render when off.
    prototile_insets: bool,
    /// `--strap-lines`: the strap-line render style (user ruling
    /// 2026-12-04, "pure strap lines, classic hankin"). The face
    /// boundaries are stroked as THIN pen lines — the base tile-border
    /// stroke scaled by `tess_core::paint::STRAP_LINE_STROKE_FACTOR`
    /// (0.3×), ink unchanged — instead of the heavy grout border, with
    /// the fills exactly as the active `--mode` picks them. Composes
    /// with the overlay flags that ride the single-tiling render
    /// (--tile-marks, --prototile-insets, --symmetry-overlay,
    /// --vertex-orbits, --highlight-reflected, --large-tile-outline,
    /// --mirror, --highlight-supertiles, --strapwork); mutually
    /// exclusive with the renders that REPLACE the tiling render
    /// (--decoration, --strapwork-bands) and with --dual-overlay (its
    /// two-group body would silently drop the style). Byte-identical
    /// to the base render when absent (off-state contract).
    strap_lines: bool,
    /// `--strapwork-bands`: the islamic-scoped strapwork mode (M245). A
    /// self-contained decoration render that paints the wall map's faces
    /// with the restrained islamic 3-tone palette (star / petal /
    /// background) rather than the two-tone scheme. It is scoped to the 36
    /// islamic-family substrate ids, requires `--strapwork DEG` (the contact
    /// angle that drives the wall map), and is mutually exclusive with
    /// `--decoration` (the two are different renders of the same wall map;
    /// this one fixes the fill style and the 3-tone face paint). It is a
    /// byte no-op when absent (off-state byte-identity is the acceptance
    /// contract). The 33 never-clean cards fail honestly with the same
    /// `DecorationError` classes `--decoration fill` surfaces (no SVG,
    /// exit 1) — there is no silent fallback to the 2-tone render.
    strapwork_bands: bool,
    /// `--palette MODE`: the role→color taxonomy of the
    /// `--strapwork-bands` render. Each mode re-combines the existing
    /// named tones (no tone is invented): `classic` is the shipped M245
    /// rule (star lapis / petal ochre / background charcoal), `invert`
    /// swaps the star and petal arms (the other reading of the wall map's
    /// 2-coloring), `mono-ochre` collapses both face roles to ochre
    /// (flat-strap reading, distinct fills 3 → 2). The background role
    /// stays charcoal in every mode. Non-`classic` modes require
    /// `--strapwork-bands` — they repaint only its 3-tone faces and the
    /// flag never touches the two-tone scheme — so they are named parse
    /// refusals without the carrier; unknown mode names are named parse
    /// errors (mirroring `--decoration`). Flag absent == `classic`
    /// (byte-identical off-state).
    palette: tess_core::svg::Palette,
    /// `--construction-lines`: the C2 construction render (islamic
    /// expansion, phase 2) — drop the generic δ-ray wall layer
    /// entirely and emit the medallion chord layer as its full
    /// supporting lines clipped to the view bbox, restricted to the
    /// orientation-class set `construction_classes`. The resulting
    /// wall map is δ-free: the `--strapwork DEG` angle is required as
    /// the family gate but does not change the construction geometry
    /// (documented, never a hidden no-op). Carrier-scoped to
    /// `dodecagon-hexagram-honeycomb` (other tilings are named
    /// refusals at render time); requires `--strapwork DEG`;
    /// mutually exclusive with `--medallion-weave`, `--motif` and
    /// `--interstitial-weave` (all select the medallion third layer);
    /// refused with `--deform` and `--dual-overlay`. Flag absent =
    /// byte-identical to the pre-phase-2 base.
    construction_lines: bool,
    /// The parsed class set of `--construction-classes` (orientation
    /// class indices, 15° each, sorted). Default {0°, 60°, 120°} — the
    /// axis grid, the measured-clean full-region cell. Every value is
    /// validated at parse time: multiples of 15 in [0, 180), no
    /// duplicates, and no forbidden consecutive triple
    /// {(165°,0°,15°), (45°,60°,75°), (105°,120°,135°)}.
    construction_classes: Vec<u8>,
    /// `--two-point-theta DEG`: the two-point θ_e contact-angle freedom
    /// (degrees, absolute engine angle) on the two-point carriers
    /// (`hankin-square-two-point`, `hankin-hex-two-point`) — the hankin
    /// cells are rebuilt through the landed two-point engine
    /// (`theta_search::two_point_cells`) at θ_e = DEG before the render,
    /// replacing the card's registered classic cells (θ_e = 45°). The
    /// absent pair member (`--two-point-delta`) defaults to the
    /// registered classic δ = 0.5 (the `--scale` defaulting rule).
    /// Parse time: finite value; render time: carrier check + engine
    /// feasibility. Refused with `--deform`.
    two_point_theta: Option<f64>,
    /// `--two-point-delta FRAC`: the two-point split-δ freedom as a
    /// fraction of the carrier's class-0 edge length, in [0.0, 1.0]
    /// (the engine range; the v2 search grid is [0.0, 0.5]). δ = 0 is
    /// the one-point midpoint regime. The value matches the v2
    /// leaderboard's `delta_frac` semantics. Absent pair member
    /// defaults to the registered classic θ_e = 45°. Refused with
    /// `--deform`.
    two_point_delta: Option<f64>,
    /// `--motif-offset LIST`: the motif-θ freedom — per-class
    /// motif-angle offsets in degrees, comma-separated, relative to each
    /// class's classic motif assignment, on the motif-θ carriers
    /// (`hankin-4-8-8-motifs`, 2 classes; `hankin-3-12-12`, 3 classes).
    /// The cells are rebuilt through the motif-path engine
    /// (`theta_search::motif_offset_cells`); for `hankin-3-12-12` that
    /// engine route differs from the registered single-point bake (the
    /// documented engine split — measured one partition ≤ 2 ulp apart at
    /// the classic assignment, byte-identical renders there; non-zero
    /// offsets are only expressible on the motif route; the registered
    /// bake is never rewritten). Parse time: finite, non-empty list;
    /// render time: carrier check + class-count match. Refused with
    /// `--deform`, `--medallion-weave`, `--motif`, `--interstitial-weave`.
    motif_offset: Option<Vec<f64>>,
}

/// Parse a float CLI value, rejecting NaN and infinities: they would
/// otherwise flow into the generators and silently produce empty output.
fn finite(v: &str, what: &str) -> Result<f64, String> {
    let f: f64 = v.parse().map_err(|_| format!("bad {what}: {v}"))?;
    if !f.is_finite() {
        return Err(format!("{what} must be a finite number: {v}"));
    }
    Ok(f)
}

/// Fixed arity + per-parameter names for `--deform` profiles (diss. §3.4.1).
fn deform_arity(name: &str) -> Option<(usize, &'static [&'static str])> {
    match name {
        "linear" => Some((4, &["a", "b", "x0", "x1"])),
        "radial" => Some((6, &["a", "b", "cx", "cy", "r0", "r1"])),
        "sine" => Some((3, &["mid", "amp", "k"])),
        _ => None,
    }
}

/// Parse the `--deform NAME ...` arm: the profile name (already consumed)
/// and its fixed numeric parameter run (scanned up to the next flag token).
/// Errors are honest named errors — never a silent clamp at parse time.
fn parse_deform(name: &str, args: &[String], i: &mut usize) -> Result<BuiltInProfile, String> {
    let (arity, names) = deform_arity(name).ok_or_else(|| {
        format!("unknown --deform profile '{name}': expected linear | radial | sine")
    })?;
    let mut params: Vec<&str> = Vec::new();
    while *i < args.len() && !args[*i].starts_with("--") {
        params.push(args[*i].as_str());
        *i += 1;
    }
    if params.len() != arity {
        return Err(format!(
            "--deform {name}: expected {arity} numeric params ({}), got {}",
            names.join(" "),
            params.len()
        ));
    }
    let mut vals = Vec::with_capacity(arity);
    for (raw, pname) in params.iter().zip(names.iter()) {
        let v: f64 = raw
            .parse()
            .map_err(|_| format!("--deform {name}: bad float '{raw}' (expected {pname})"))?;
        if !v.is_finite() {
            return Err(format!("--deform {name}: {pname} must be a finite float: '{raw}'"));
        }
        vals.push(v);
    }
    match name {
        "linear" => {
            let (a, b, x0, x1) = (vals[0], vals[1], vals[2], vals[3]);
            if x0 == x1 {
                return Err("--deform linear: x0 and x1 must differ (the ramp span)".into());
            }
            Ok(BuiltInProfile::Linear { a, b, x0, x1 })
        }
        "radial" => {
            let (a, b, cx, cy, r0, r1) = (vals[0], vals[1], vals[2], vals[3], vals[4], vals[5]);
            if r0 == r1 {
                return Err("--deform radial: r0 and r1 must differ (the ramp span)".into());
            }
            Ok(BuiltInProfile::Radial {
                a,
                b,
                c: Vec2::new(cx, cy),
                r0,
                r1,
            })
        }
        "sine" => {
            let (mid, amp, k) = (vals[0], vals[1], vals[2]);
            Ok(BuiltInProfile::Sine { mid, amp, k })
        }
        _ => unreachable!("deform_arity already rejected '{name}'"),
    }
}

/// Resolve the parsed deformation profile against the substrate's Phase-A
/// envelope (`tess_tilings::envelope_for`) — the documented clamp policy
/// (diss. §3.4.1):
///
/// * no validated envelope for the substrate → named error (never a guess);
/// * profile nominal range entirely disjoint from the envelope → named
///   error "params outside envelope" — no silent clamp;
/// * otherwise → a closure snapping every point to the nearest closed
///   angle (clamping to the envelope is the correct behaviour).
///
/// Pure: the envelope is passed in so the error policy is unit-testable.
fn resolve_deform<'a>(
    profile: BuiltInProfile,
    envelope: Option<&'a [f64]>,
    substrate_id: &str,
) -> Result<impl Fn(Vec2) -> f64 + 'a, String> {
    let envelope = envelope.ok_or_else(|| {
        format!(
            "no validated δ-envelope for substrate '{substrate_id}' — not a strapwork engine substrate"
        )
    })?;
    let (lo, hi) = profile.nominal_range();
    if !envelope.iter().any(|&e| e >= lo && e <= hi) {
        return Err(format!(
            "--deform profile range {lo:.3}..{hi:.3} is outside the validated δ-envelope [{}] for substrate '{substrate_id}' — params outside envelope",
            envelope
                .iter()
                .map(|e| format!("{e:.1}°"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    Ok(move |q: Vec2| {
        snap_to_envelope(profile.delta(q), envelope)
            .expect("envelope is non-empty and profile parameters are finite")
    })
}

/// Parse + validate export arguments. Kept free of registry or filesystem
/// access so the error paths are unit-testable.
fn parse_export(args: &[String]) -> Result<ExportArgs, String> {
    let mut a = ExportArgs {
        tiling: String::new(),
        abs_card: None,
        width: 1200,
        height: 800,
        out: "tessellix.svg".into(),
        scale: None,
        rotation: 0.0,
        mode: ColorMode::Pattern,
        params: Vec::new(),
        strapwork: None,
        deform: None,
        decoration: None,
        band_w: 0.1,
        medallion_weave: false,
        motif: None,
        interstitial_weave: None,
        center: None,
        highlight_supertiles: false,
        mirror: false,
        dual_overlay: false,
        symmetry_overlay: false,
        vertex_orbits: false,
        highlight_reflected: false,
        large_tile_outline: false,
        tile_marks: false,
        prototile_insets: false,
        strap_lines: false,
        strapwork_bands: false,
        palette: tess_core::svg::Palette::Classic,
        construction_lines: false,
        construction_classes: tess_core::construction::DEFAULT_CLASSES.to_vec(),
        two_point_theta: None,
        two_point_delta: None,
        motif_offset: None,
    };
    let mut i = 0;
    let mut band_w_seen = false;
    let mut classes_seen = false;
    // Flag keys as seen on the CLI (in order), used by the --abs carry
    // audit below.
    let mut keys: Vec<&str> = Vec::new();
    let next = |i: &mut usize| -> Result<String, String> {
        if *i >= args.len() {
            return Err(format!(
                "missing value for {}",
                args[(*i).saturating_sub(1)]
            ));
        }
        let v = args[*i].clone();
        *i += 1;
        Ok(v)
    };
    while i < args.len() {
        let key = args[i].as_str();
        i += 1;
        keys.push(key);
        match key {
            "--tiling" => a.tiling = next(&mut i)?,
            "--abs" => a.abs_card = Some(next(&mut i)?),
            "--width" => {
                a.width = next(&mut i)?
                    .parse::<u32>()
                    .map_err(|_| "bad --width".to_string())?
            }
            "--height" => {
                a.height = next(&mut i)?
                    .parse::<u32>()
                    .map_err(|_| "bad --height".to_string())?
            }
            "--out" | "-o" => a.out = next(&mut i)?,
            "--scale" => a.scale = Some(finite(&next(&mut i)?, "--scale")?),
            "--rotation" => a.rotation = finite(&next(&mut i)?, "--rotation")?,
            "--mode" => {
                a.mode = ColorMode::parse(&next(&mut i)?).ok_or_else(|| "bad --mode".to_string())?
            }
            "--strapwork" => a.strapwork = Some(finite(&next(&mut i)?, "--strapwork")?),
            "--deform" => {
                let name = next(&mut i)?;
                a.deform = Some(parse_deform(&name, args, &mut i)?);
            }
            "--decoration" => {
                let v = next(&mut i)?;
                a.decoration = Some(Decoration::parse(&v).ok_or_else(|| {
                    format!(
                        "bad --decoration '{v}': \
                         expected fill | outline | interlace | outline-interlace"
                    )
                })?);
            }
            "--band-w" => {
                band_w_seen = true;
                a.band_w = finite(&next(&mut i)?, "--band-w")?;
            }
            "--highlight-supertiles" => a.highlight_supertiles = true,
            "--highlight-reflected" => a.highlight_reflected = true,
            "--large-tile-outline" => a.large_tile_outline = true,
            "--medallion-weave" => a.medallion_weave = true,
            "--motif" => {
                // §22e motif layer selector: value-bearing (`22e` |
                // `aa`), and unknown values are refused by name at
                // parse time (mirroring --decoration).
                let v = next(&mut i)?;
                if v != "22e" && v != "aa" {
                    return Err(format!("bad --motif '{v}': expected 22e | aa"));
                }
                a.motif = Some(v);
            }
            "--interstitial-weave" => {
                // Declared interstitial secondary (islamic expansion,
                // phase 1): value-bearing `plain:<deg>` | `star:<deg>`;
                // unknown values are refused by name at parse time
                // (mirroring --motif / --decoration). The figure is
                // chosen, never inferred from --strapwork.
                let v = next(&mut i)?;
                let (kind, deg_s) = v.split_once(':').ok_or_else(|| {
                    format!(
                        "bad --interstitial-weave '{v}': expected plain:<deg> or star:<deg>"
                    )
                })?;
                let deg = finite(deg_s, "--interstitial-weave angle")?;
                if deg < 0.0 {
                    return Err(format!(
                        "--interstitial-weave angle must be >= 0: {deg}"
                    ));
                }
                let sel = match kind {
                    "plain" => tess_tilings::medallion::weave::InterstitialSel::Plain { deg },
                    "star" => tess_tilings::medallion::weave::InterstitialSel::Star { deg },
                    other => {
                        return Err(format!(
                            "bad --interstitial-weave '{v}': unknown kind '{other}' \
                             (expected plain or star)"
                        ))
                    }
                };
                a.interstitial_weave = Some(sel);
            }
            "--mirror" => a.mirror = true,
            "--dual-overlay" => a.dual_overlay = true,
            "--symmetry-overlay" => a.symmetry_overlay = true,
            "--vertex-orbits" => a.vertex_orbits = true,
            "--tile-marks" => a.tile_marks = true,
            "--prototile-insets" => a.prototile_insets = true,
            "--strap-lines" => a.strap_lines = true,
            "--strapwork-bands" => a.strapwork_bands = true,
            "--palette" => {
                // Palette taxonomy for the strapwork-bands render:
                // value-bearing `classic` | `invert` | `mono-ochre`;
                // unknown values are refused by name at parse time
                // (mirroring --decoration / --motif / the M247
                // carrier-refusal pattern). The mode rides only on the
                // ThreeTone carrier (validated below).
                let v = next(&mut i)?;
                a.palette = tess_core::svg::Palette::parse(&v).ok_or_else(|| {
                    format!(
                        "bad --palette '{v}': unknown mode (expected {})",
                        tess_core::svg::PALETTE_MODES.join(" | ")
                    )
                })?;
            }
            "--construction-lines" => a.construction_lines = true,
            "--construction-classes" => {
                // The C2 orientation-class set: comma-separated degrees,
                // each validated to the 15° grid in [0, 180), no
                // duplicates, and the SET must avoid the three
                // forbidden consecutive triples (three consecutive
                // 15° classes meet three-at-a-point; the not2 gate
                // refuses that map). Every failure is a named parse
                // error carrying the raw value.
                let v = next(&mut i)?;
                a.construction_classes = tess_core::construction::parse_classes(&v)?;
                classes_seen = true;
            }
            "--center" => {
                let v = next(&mut i)?;
                let (x_s, y_s) = v.split_once(',').ok_or_else(|| {
                    format!("bad --center '{v}': expected X,Y")
                })?;
                a.center = Some((
                    finite(x_s, "--center x")?,
                    finite(y_s, "--center y")?,
                ));
            }
            "--two-point-theta" => {
                a.two_point_theta = Some(finite(&next(&mut i)?, "--two-point-theta")?);
            }
            "--two-point-delta" => {
                let v = finite(&next(&mut i)?, "--two-point-delta")?;
                if !(0.0..=1.0).contains(&v) {
                    return Err(format!(
                        "bad --two-point-delta {v}: expected a fraction in [0.0, 1.0] (the engine range; the v2 search grid is [0.0, 0.5])"
                    ));
                }
                a.two_point_delta = Some(v);
            }
            "--motif-offset" => {
                // Offset-relative grammar ONLY (the arbitrary motif-spec
                // grammar stays internal to the evaluator): a
                // comma-separated finite f64 per tile class. The
                // class-count check is a render-time (export-pipeline)
                // named refusal — the carrier is resolved there.
                let v = next(&mut i)?;
                let mut offsets = Vec::new();
                for (k, part) in v.split(',').enumerate() {
                    offsets.push(finite(part, &format!("--motif-offset offset {k}"))?);
                }
                a.motif_offset = Some(offsets);
            }
            "--param" => {
                let v = next(&mut i)?;
                let (id, value) = v
                    .split_once('=')
                    .ok_or_else(|| format!("bad --param '{v}': expected ID=VALUE"))?;
                if id.is_empty() || value.is_empty() {
                    return Err(format!("bad --param '{v}': expected ID=VALUE"));
                }
                a.params.push((id.to_string(), value.to_string()));
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    if a.tiling.is_empty() && a.abs_card.is_none() {
        return Err("--tiling is required (see `tess-tui list`)".into());
    }
    if let Some(id) = &a.abs_card {
        if id.is_empty() {
            return Err("--abs requires a card id (see `tess-tui export --abs sphere-33`)".into());
        }
        // The abs route owns its render surface (bbox-fit, fixed default
        // paint): every tiling-export flag is a named refusal, never a
        // silent no-op (house doctrine, M251 precedent).
        if let Some(k) = keys
            .iter()
            .find(|k| **k != "--abs" && **k != "--out" && **k != "-o")
        {
            return Err(format!(
                "{k} is a tiling-export flag: --abs renders carry only --out (the card renders at its exact wire bbox with the fixed default palette)"
            ));
        }
    }
    if a.width == 0 || a.height == 0 {
        return Err("--width and --height must be > 0".into());
    }
    if let Some(s) = a.scale {
        if s <= 0.0 {
            return Err("--scale must be a positive number".into());
        }
    }
    if a.strapwork.is_some() && a.deform.is_some() {
        return Err(
            "--strapwork and --deform are mutually exclusive: --deform replaces the constant contact angle"
                .into(),
        );
    }
    if a.decoration.is_some() && a.strapwork.is_none() && a.deform.is_none() {
        return Err(
            "--decoration requires --strapwork DEG or --deform PROFILE (the decoration decorates the strapwork walls)"
                .into(),
        );
    }
    if a.medallion_weave && a.deform.is_some() {
        return Err(
            "--medallion-weave requires --strapwork DEG: the medallion third layer fuses at a constant contact angle (deformation profiles are not supported)".into(),
        );
    }
    if a.medallion_weave && a.strapwork.is_none() {
        return Err("--medallion-weave requires --strapwork DEG".into());
    }
    // ── θ-freedom conflicts (the rebuild-cells route re-runs the cell
    //    engines, so any flag that consumes the registered cells or
    //    re-reads the medallion layer off them is a named conflict;
    //    mirroring the --construction-lines exclusion cluster) ──
    if (a.two_point_theta.is_some() || a.two_point_delta.is_some()) && a.deform.is_some() {
        return Err(
            "--two-point-theta/--two-point-delta are not applicable with --deform (the deformation profile consumes the registered cells; the two-point route rebuilds them)"
                .into(),
        );
    }
    if a.motif_offset.is_some() && a.deform.is_some() {
        return Err(
            "--motif-offset is not applicable with --deform (the deformation profile consumes the registered cells; the motif-offset route rebuilds them)"
                .into(),
        );
    }
    for (flag, on) in [
        ("--medallion-weave", a.medallion_weave),
        ("--motif", a.motif.is_some()),
        ("--interstitial-weave", a.interstitial_weave.is_some()),
    ] {
        if a.motif_offset.is_some() && on {
            return Err(format!(
                "{flag} and --motif-offset are mutually exclusive: {flag} reads the medallion layer off the registered cells, which --motif-offset rebuilds"
            ));
        }
    }
    if a.motif.is_some() && a.deform.is_some() {
        return Err(
            "--motif requires --strapwork DEG: the motif record layer fuses at a constant contact angle (deformation profiles are not supported)"
                .into(),
        );
    }
    if a.motif.is_some() && a.strapwork.is_none() {
        return Err("--motif requires --strapwork DEG".into());
    }
    if a.motif.is_some() && a.medallion_weave {
        return Err(
            "--motif and --medallion-weave are mutually exclusive: both select the medallion third layer"
                .into(),
        );
    }
    // ── --construction-lines (islamic expansion, phase 2, design doc
    //    .scratch/islamic-phase2/DESIGN-PHASE2.md §0 C2) ──
    // The construction render replaces the wall map with the medallion
    // chord layer's full supporting lines (class-filtered, clipped to
    // the view bbox) and drops the generic δ-ray layer entirely.
    if a.construction_lines && a.deform.is_some() {
        return Err(
            "--construction-lines is not applicable with --deform (the construction map is δ-free: the generic δ-ray layer is dropped entirely, so there is no contact angle to deform; the render requires --strapwork DEG)"
                .into(),
        );
    }
    if a.construction_lines && a.strapwork.is_none() {
        return Err("--construction-lines requires --strapwork DEG".into());
    }
    if a.construction_lines && a.medallion_weave {
        return Err(
            "--construction-lines and --medallion-weave are mutually exclusive: both select the medallion third layer"
                .into(),
        );
    }
    if a.construction_lines && a.motif.is_some() {
        return Err(
            "--construction-lines and --motif are mutually exclusive: both select the medallion third layer"
                .into(),
        );
    }
    if a.construction_lines && a.interstitial_weave.is_some() {
        return Err(
            "--construction-lines and --interstitial-weave are mutually exclusive: both select the medallion third layer"
                .into(),
        );
    }
    if a.construction_lines && a.dual_overlay {
        return Err(
            "--construction-lines is not applicable with --dual-overlay (the construction lines derive from the medallion third layer, which the two-group overlay render does not support)"
                .into(),
        );
    }
    if classes_seen && !a.construction_lines {
        return Err(
            "--construction-classes requires --construction-lines (the class set restricts the construction render's orientation classes)"
                .into(),
        );
    }
    // ── --interstitial-weave (islamic expansion, phase 1) ──
    if a.interstitial_weave.is_some() && a.deform.is_some() {
        return Err(
            "--interstitial-weave requires --strapwork DEG: the interstitial secondary fuses at a constant contact angle (deformation profiles are not supported)"
                .into(),
        );
    }
    if a.interstitial_weave.is_some() && a.motif.is_some() {
        return Err(
            "--interstitial-weave and --motif are mutually exclusive: both select the medallion third layer"
                .into(),
        );
    }
    if a.interstitial_weave.is_some() && a.dual_overlay {
        return Err(
            "--interstitial-weave is not applicable with --dual-overlay (the secondary fuses the interstitial layer into the wall map, which the two-group overlay render does not support)"
                .into(),
        );
    }
    if a.interstitial_weave.is_some() && a.strapwork.is_none() {
        return Err("--interstitial-weave requires --strapwork DEG".into());
    }
    if a.interstitial_weave.is_some() && !a.medallion_weave {
        return Err(
            "--interstitial-weave requires --medallion-weave: the declared secondary rides on the fused medallion layer"
                .into(),
        );
    }
    // The no-op trap: a `plain` secondary at the fused map's own
    // contact angle re-derives the implicit generic interstice layer
    // exactly (the fused map's generic firing already runs on the kept
    // seed-2 tiles, per-tile independent) — byte-identical output,
    // which would make `on != off` unprovable. Refuse by name instead
    // of emitting an identical file.
    if let (
        Some(tess_tilings::medallion::weave::InterstitialSel::Plain { deg }),
        Some(d),
    ) = (a.interstitial_weave, a.strapwork)
    {
        if (deg - d).abs() < 1e-12 {
            return Err(format!(
                "--interstitial-weave plain:{deg} is a no-op at --strapwork {d}: the generic interstice layer already fires at that exact angle (pass a different plain angle or a star figure)"
            ));
        }
    }
    if band_w_seen && a.decoration.is_none() {
        return Err("--band-w requires --decoration".into());
    }
    if a.band_w <= 0.0 {
        return Err("--band-w must be a positive number".into());
    }
    if a.highlight_supertiles && a.decoration.is_some() {
        return Err(
            "--highlight-supertiles is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.mirror && a.decoration.is_some() {
        return Err(
            "--mirror is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.dual_overlay && a.decoration.is_some() {
        return Err(
            "--dual-overlay is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.dual_overlay && a.medallion_weave {
        return Err(
            "--dual-overlay is not applicable with --medallion-weave (the weave fuses the medallion third layer into the wall map, which the two-group overlay render does not support)"
                .into(),
        );
    }
    if a.dual_overlay && a.motif.is_some() {
        return Err(
            "--dual-overlay is not applicable with --motif (the motif fuses the record layer into the wall map, which the two-group overlay render does not support)"
                .into(),
        );
    }
    if a.symmetry_overlay && a.decoration.is_some() {
        return Err(
            "--symmetry-overlay is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.vertex_orbits && a.decoration.is_some() {
        return Err(
            "--vertex-orbits is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.vertex_orbits && a.dual_overlay {
        return Err(
            "--vertex-orbits is not applicable with --dual-overlay (the dual frame's vertices are the primal's face centers, so the primal's orbit dots would not track the dual's geometry)"
                .into(),
        );
    }
    if a.highlight_reflected && a.decoration.is_some() {
        return Err(
            "--highlight-reflected is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.large_tile_outline && a.decoration.is_some() {
        return Err(
            "--large-tile-outline is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.tile_marks && a.decoration.is_some() {
        return Err(
            "--tile-marks is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.tile_marks && a.dual_overlay {
        return Err(
            "--tile-marks is not applicable with --dual-overlay (the marks name the copies of one single-tiling render; the two-group overlay render would silently drop them)"
                .into(),
        );
    }
    if a.prototile_insets && a.decoration.is_some() {
        return Err(
            "--prototile-insets is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.prototile_insets && a.dual_overlay {
        return Err(
            "--prototile-insets is not applicable with --dual-overlay (the two-group overlay render would silently drop the insets)"
                .into(),
        );
    }
    if a.strap_lines && a.decoration.is_some() {
        return Err(
            "--strap-lines is not applicable with --decoration (the decoration replaces the tiling render)"
                .into(),
        );
    }
    if a.strap_lines && a.dual_overlay {
        return Err(
            "--strap-lines is not applicable with --dual-overlay (the two-group overlay render would silently drop the strap-line borders: the style thins the single-tiling boundary pass)"
                .into(),
        );
    }
    // ── --strapwork-bands (M245, islamic-scoped strapwork mode) ──
    // The mode replaces the tiling render with a decoration render of the
    // wall map (the 3-tone face paint), so it composes exactly like
    // --decoration: mutually exclusive with it, and refused by every
    // "replaces the tiling render" overlay flag.
    if a.strapwork_bands && a.decoration.is_some() {
        return Err(
            "--strapwork-bands is not applicable with --decoration (both select a decoration render of the wall map; --strapwork-bands fixes the fill style and the 3-tone face paint)"
                .into(),
        );
    }
    if a.strapwork_bands && a.strapwork.is_none() {
        return Err(
            "--strapwork-bands requires --strapwork DEG (the strapwork contact angle drives the wall map)"
                .into(),
        );
    }
    if a.strapwork_bands
        && !tess_tilings::families::classify_into(&a.tiling)
            .map(|c| c.families.contains(&"Islamic"))
            .unwrap_or(false)
    {
        let tiling_name = a.tiling.clone();
        return Err(format!(
            "--strapwork-bands applies only to islamic-family substrates; tiling '{tiling_name}' is not an islamic substrate"
        ));
    }
    // The mode replaces the tiling render, so every overlay flag that keys
    // off the tiling render is a named refusal (mirroring the --decoration
    // exclusions above) — never a silent no-op.
    for (flag, on) in [
        ("--highlight-supertiles", a.highlight_supertiles),
        ("--mirror", a.mirror),
        ("--dual-overlay", a.dual_overlay),
        ("--symmetry-overlay", a.symmetry_overlay),
        ("--vertex-orbits", a.vertex_orbits),
        ("--highlight-reflected", a.highlight_reflected),
        ("--large-tile-outline", a.large_tile_outline),
        ("--tile-marks", a.tile_marks),
        ("--prototile-insets", a.prototile_insets),
        ("--strap-lines", a.strap_lines),
    ] {
        if on && a.strapwork_bands {
            return Err(format!(
                "{flag} is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)"
            ));
        }
    }
    // ── --palette (role→color taxonomy of the strapwork-bands render) ──
    // The non-`classic` modes repaint only the 3-tone face roles, so they
    // need the `--strapwork-bands` carrier — never a silent no-op on a
    // two-tone render (the M247 carrier-refusal pattern). `classic` is the
    // shipped rule everywhere, so it is accepted with or without it, and
    // both flag-absent and explicit `classic` route to the shipped
    // FacePaint::ThreeTone (byte-identical off-state by construction).
    if a.palette != tess_core::svg::Palette::Classic && !a.strapwork_bands {
        return Err(format!(
            "--palette {} requires --strapwork-bands (the palette modes repaint the 3-tone faces of the strapwork-bands render; classic is the shipped default everywhere else)",
            a.palette.name()
        ));
    }
    Ok(a)
}

/// The dual-overlay export (C2): the card and its centroid dual, two
/// named groups in one frame — the primal (the card's own table, generated
/// by the caller above) painted first over the dual, which paints on top.
/// The dual is generated with the same params and region as the primal,
/// and the two groups share the scaffolding (paper, y-flip, viewBox).
/// The strapwork walls come from the primal render; they are painted
/// once on top of both groups (never re-derived from the dual).
/// `mirror` and `highlight_supertiles` compose with the overlay exactly
/// as with the plain render — each group mirrors/highlights itself.
///
/// Named refusals: the card is not dualizable (only the 31 LatticeTiling
/// cards and the 81 isohedral cards are — every other card: aperiodic,
/// girih, hankin, non-lattice wallpaper families, carry no centroid
/// dual), the dual is degenerate for the query, or generation refused.
/// The overlay never silently drops a dual.
fn render_dual_overlay(
    a: &ExportArgs,
    region: &tess_core::BBox,
    primal_tiles: &[tess_core::Tile],
    walls: &[tess_core::strapwork::Wall],
    params: &tess_core::params::ParamSet,
) -> Result<(String, usize), String> {
    let card = tess_tilings::dual::dual_primal_for(&a.tiling).ok_or_else(|| {
        format!(
            "card '{}' is not dualizable: --dual-overlay renders a card + its centroid dual, available for the 31 LatticeTiling cards (the Laves, dual-and-regular set — see `tess-tui list`) and all 81 isohedral cards; non-lattice cards (aperiodic, girih, hankin, non-lattice wallpaper families) carry no centroid dual",
            a.tiling
        )
    })?;
    let dual_tiling = tess_tilings::dual::dual(&card, params).ok_or_else(|| {
        format!(
            "card '{}': centroid dual is degenerate (no dual cells); refusing to emit a partial overlay",
            a.tiling
        )
    })?;
    let dual_result = dual_tiling.generate(
        params,
        &tess_core::Query { region: *region },
    );
    if let Some(msg) = dual_result.message {
        return Err(msg.to_string());
    }
    // Self-dual regular: square is self-dual — the dual (a half-cell
    // shift of the same grid) paints on top of the primal, nearly
    // identical geometry. Note, never a refusal; the SVG is written.
    if a.tiling == "square" {
        eprintln!(
            "note: 'square' is self-dual — the dual overlay double-paints nearly identical geometry (the dual is the same grid shifted by half a cell); the SVG is still written"
        );
    }
    let svg = tess_core::svg::render_svg_dual_overlay_aperiodic(
        primal_tiles,
        &dual_result.tiles,
        region,
        a.mode,
        walls,
        a.highlight_supertiles,
        a.mirror,
        tess_core::svg::AperiodicToggles {
            highlight_reflected: a.highlight_reflected,
            large_tile_outline: a.large_tile_outline,
        },
    );
    Ok((svg, dual_result.tiles.len()))
}

/// Process-level export registry cache (M304): export helpers in tests call the
/// export route hundreds of times. `Registry::new()` materializes every card
/// factory (~110 s user at the dod tip) while the export geometry itself costs
/// ~1 s, so rebuilding the registry per call dominates test wall. The registry
/// is immutable after construction; one shared instance is safe (all `Tiling`
/// impls are `Send + Sync`).
fn export_registry() -> &'static tess_core::Registry {
    static EXPORT_REGISTRY: std::sync::OnceLock<tess_core::Registry> = std::sync::OnceLock::new();
    EXPORT_REGISTRY.get_or_init(tess_tilings::registry)
}

fn export(args: &[String]) -> Result<(), String> {
    let a = parse_export(args)?;

    // `export --abs CARD_ID` (design S4, absolute-geometry L1): additive
    // route to `render_svg_abs` — faces (two-tone chamber coloring), true
    // 36-arc wire, card-exact bbox; the fixed default paint constant is
    // `svg_abs::ABS_DEFAULT_PAINT` (ODM-3, documented in the USAGE row).
    // Miter/offset join elements are computed and battery-verified inside
    // the plan but their render path is L4. No render/svg.rs code is on
    // this path (S4 "what does NOT change").
    if let Some(id) = &a.abs_card {
        let card = tess_core::abs::abs_registry_lookup(id).ok_or_else(|| {
            format!(
                "unknown abs card: {id} (registry: {})",
                tess_core::abs::abs_registry()
                    .iter()
                    .map(|c| c.id)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
        let svg = match card.id {
            "sphere-33" => tess_core::abs::svg_abs::render_svg_abs(
                &tess_core::abs::wire_bbox(),
                &tess_core::abs::plan(),
                tess_core::abs::svg_abs::ABS_DEFAULT_PAINT,
            ),
            "hyp-45" => tess_core::abs::svg_abs::render_svg_abs(
                &tess_core::abs::hyp45_wire_bbox(),
                &tess_core::abs::hyp45_plan(),
                tess_core::abs::svg_abs::ABS_DEFAULT_PAINT,
            ),
            other => return Err(format!("abs card '{other}' has no render route")),
        };
        std::fs::write(&a.out, svg).map_err(|e| format!("failed to write {}: {e}", a.out))?;
        println!("wrote {} (abs card {})", a.out, card.id);
        return Ok(());
    }

    let registry = export_registry();
    let tiling = registry
        .get(&a.tiling)
        .ok_or_else(|| format!("unknown tiling: {}", a.tiling))?;
    let mut params = tess_core::params::ParamSet::default_for(tiling.params());
    // Export-path fallback (E14): an explicit --scale wins (Some(v)); absent
    // the flag, the tiling's declared default scale is used — the same
    // ParamSet::default_for(specs) path the GUI uses — instead of a
    // hardcoded 1.0. Tilings with no declared scale spec fall back to 1.0.
    let scale = a.scale.unwrap_or_else(|| {
        params
            .get(tess_tilings::lattice::SCALE_ID)
            .and_then(|v| v.as_f64())
            .unwrap_or(1.0)
    });
    params.set(tess_tilings::lattice::SCALE_ID, ParamValue::Float(scale));
    params.set(
        tess_tilings::lattice::ROTATION_ID,
        ParamValue::Angle(a.rotation),
    );
    // Generic --param ID=VALUE overrides, resolved against the tiling's
    // self-describing specs (ParamId holds a 'static str, so match on the
    // spec's own id, then set it with the kind-appropriate value).
    for (id, value) in &a.params {
        let spec = tiling
            .params()
            .iter()
            .find(|s| s.id.as_str() == id)
            .ok_or_else(|| {
                let name = a.tiling.clone();
                // The cell-axis carriers' underdetermined θ/δ freedoms
                // are NOT --param parameters (a typed flag surface, not
                // the generic parameter-override grammar): the refusal
                // names the freedom flags for the four cell-axis
                // carriers.
                let freedom = match name.as_str() {
                    "hankin-square-two-point" | "hankin-hex-two-point" => {
                        "; this carrier's cell freedoms are the --two-point-theta/--two-point-delta flags"
                    }
                    "hankin-4-8-8-motifs" | "hankin-3-12-12" => {
                        "; this carrier's cell freedom is the --motif-offset flag"
                    }
                    _ => "",
                };
                format!("unknown parameter '{id}' for tiling '{name}' (see `tess-tui list`{freedom})")
            })?;
        let v = match spec.kind {
            ParamKind::Float { .. } => {
                ParamValue::Float(finite(value, &format!("value for parameter '{id}'"))?)
            }
            ParamKind::Angle { .. } => {
                ParamValue::Angle(finite(value, &format!("value for parameter '{id}'"))?)
            }
            ParamKind::Int { .. } => ParamValue::Int(
                value
                    .parse()
                    .map_err(|_| format!("bad value for parameter '{id}': {value}"))?,
            ),
            ParamKind::Bool { .. } => match value.as_str() {
                "true" | "on" | "1" => ParamValue::Bool(true),
                "false" | "off" | "0" => ParamValue::Bool(false),
                _ => return Err(format!("bad boolean value for parameter '{id}': {value}")),
            },
        };
        params.set(spec.id, v);
    }

    // View centered at --center (default origin), ~20 world units tall at scale 1.
    let world_h = 20.0 / scale.max(1e-9);
    let world_w = world_h * a.width as f64 / a.height as f64;
    let (cx, cy) = a.center.unwrap_or((0.0, 0.0));
    let region = tess_core::BBox::new(
        tess_core::Vec2::new(cx - world_w / 2.0, cy - world_h / 2.0),
        tess_core::Vec2::new(cx + world_w / 2.0, cy + world_h / 2.0),
    );
    // The θ-freedom rebuild-cells route (--two-point-theta /
    // --two-point-delta / --motif-offset): when any of the three is set,
    // the carrier's cells are rebuilt through the landed θ-search engines
    // (theta_search::two_point_cells / motif_offset_cells — the named
    // refusals for non-carriers, class-count mismatches and infeasible
    // freedom points live there) and the rebuilt instance (the registered
    // carrier constructor with cells replaced) generates the tiles. The
    // SAME pipeline (walls, overlays, modes, SVG emission) then runs on
    // the rebuilt tiles. Absent flags = the registered path,
    // byte-identical (the off-state contract).
    let rebuilt: Option<tess_tilings::lattice::LatticeTiling> =
        if a.two_point_theta.is_some() || a.two_point_delta.is_some() || a.motif_offset.is_some()
        {
            let (cells, report) = if let Some(offsets) = &a.motif_offset {
                tess_tilings::theta_search::motif_offset_cells(&a.tiling, offsets)?
            } else {
                // The absent pair member defaults to the registered
                // classic (θ_e = 45°, δ = 0.5 — the hankin
                // square/hex two-point registration constants), the
                // same defaulting rule as --scale.
                let theta = a.two_point_theta.unwrap_or(45.0);
                let delta = a.two_point_delta.unwrap_or(0.5);
                tess_tilings::theta_search::two_point_cells(&a.tiling, theta, delta)?
            };
            if !report.complete {
                return Err(format!(
                    "the θ-freedom rebuild for '{}' produced an incomplete pairing",
                    a.tiling
                ));
            }
            let mut rt = match a.tiling.as_str() {
                "hankin-square-two-point" => tess_tilings::families::islamic::hankin_square_two_point::hankin_square_two_point(),
                "hankin-hex-two-point" => tess_tilings::families::islamic::hankin_hex::hankin_hex_two_point(),
                "hankin-4-8-8-motifs" => tess_tilings::families::islamic::hankin_4_8_8_motifs::hankin_4_8_8_motifs(),
                "hankin-3-12-12" => tess_tilings::families::islamic::hankin_3_12_12::hankin_3_12_12(),
                // Unreachable: the wrappers above refuse non-carrier ids
                // by name before this match runs.
                other => {
                    return Err(format!(
                        "tiling '{other}' does not carry a θ-search cell freedom"
                    ))
                }
            };
            rt.cells = cells;
            Some(rt)
        } else {
            None
        };
    let result = match &rebuilt {
        Some(rt) => rt.generate(&params, &tess_core::Query { region }),
        None => tiling.generate(&params, &tess_core::Query { region }),
    };
    if let Some(msg) = result.message {
        return Err(msg.into());
    }

    // Hankin PIC strapwork overlay (M57 layer mode): walls at the given
    // contact angle over whatever tiles were generated. Absent flag = no
    // overlay, and the SVG is byte-identical to the pre-M57 export.
    // With --medallion-weave (design doc
    // docs/medallion-third-layer-design.md): the tiling's medallion
    // layer (hull-seed suppression + record chords) is fused into the
    // wall map, and the decoration gate can name the record behind an
    // open end. Flag absent = the two-layer pipeline byte-identically.
    // With --construction-lines (islamic expansion, phase 2): the
    // medallion chord layer is emitted as full supporting lines
    // clipped to the view bbox, class-filtered, and the generic δ-ray
    // layer is dropped — the map is δ-free. Non-carrier cards are
    // named refusals (never silent no-ops).
    let (walls, med) = if let Some(profile) = &a.deform {
        let f = resolve_deform(*profile, tess_tilings::envelope_for(&a.tiling), &a.tiling)?;
        (
            tess_core::strapwork::walls_with_delta(&result.tiles, f),
            None,
        )
    } else {
        match a.strapwork {
            Some(delta) if a.construction_lines => {
                // The C2 construction render (islamic expansion,
                // phase 2): the medallion chord layer as full
                // supporting lines clipped to the view bbox,
                // restricted to the validated orientation-class set;
                // the generic δ-ray layer is dropped (the map is
                // δ-free — `delta` rides the arm for gate symmetry
                // only, it does not enter the construction geometry).
                // A non-carrier card is a named refusal, never a
                // silent no-op (the carrier check is here, at render
                // time, mirroring the interstitial arm).
                let wv = tess_tilings::medallion::weave::fused_construction_lines(
                    tiling,
                    &result.tiles,
                    &region,
                    &a.construction_classes,
                )
                .ok_or_else(|| {
                    format!(
                        "--construction-lines is not carried by tiling '{}' (carriers: {})",
                        a.tiling,
                        tess_tilings::medallion::weave::construction_carriers().join(", ")
                    )
                })?;
                // The all-empty class-set refusal (islamic expansion,
                // phase 2 — the silent no-op the census found): the
                // parse layer enforces the forbidden triples, but a
                // class set whose EVERY class is off the carrier's
                // arrangement (every class carrying no canonical line
                // on this chord layer) would render a blank page with
                // exit 0. The carrier's effective alphabet is derived
                // from the actual canonical-line data at render time —
                // never a hardcoded list. A mixed set (>= 1 class
                // draws) keeps rendering byte-identical: off-arrangement
                // classes are harmless filters, never a refusal.
                let extra: &[tess_core::strapwork::Wall] = wv
                    .med
                    .as_ref()
                    .map_or(&[], |m| m.extra.as_slice());
                let empty = tess_core::construction::empty_classes(
                    extra,
                    &a.construction_classes,
                );
                if empty.len() == a.construction_classes.len() && !empty.is_empty() {
                    let deg = |c: u8| 15 * c as u32;
                    let join_list = |v: &[u8]| -> String {
                        let d: Vec<String> = v.iter().map(|c| format!("{}°", deg(*c))).collect();
                        match d.len() {
                            0 => String::new(),
                            1 => d[0].clone(),
                            2 => format!("{} and {}", d[0], d[1]),
                            _ => format!("{} and {}", d[..d.len() - 1].join(", "), d[d.len() - 1]),
                        }
                    };
                    return Err(format!(
                        "--construction-lines resolves to zero canonical lines on tiling '{}': the class set is entirely off the carrier's arrangement (empty classes: {}; the carrier's effective alphabet is {}; add a class the carrier actually draws)",
                        a.tiling,
                        join_list(&empty),
                        join_list(&tess_core::construction::arrangement_alphabet(extra)),
                    ));
                }
                (wv.walls, wv.med)
            }
            Some(delta) if a.interstitial_weave.is_some() => {
                // Declared interstitial secondary (islamic expansion,
                // phase 1): the card's *chosen* interstice figure, fused
                // into the same medallion layer as the primary record.
                // Parse guarantees --medallion-weave is set (so the row's
                // primary layer exists) and rejects --motif, so this arm
                // subsumes the medallion-weave arm in that case. A
                // non-carrier card is a named refusal, never a silent
                // no-op (the carrier check is here, at render time, not
                // in the registry-free parse).
                let sel = a.interstitial_weave
                    .expect("--interstitial-weave parsed as Some");
                let wv = tess_tilings::medallion::weave::fused_weave_interstitial(
                    tiling,
                    &result.tiles,
                    &region,
                    delta,
                    sel,
                )
                .ok_or_else(|| {
                    format!(
                        "--interstitial-weave is not carried by tiling '{}' (carriers: {})",
                        a.tiling,
                        tess_tilings::medallion::weave::interstitial_carriers().join(", ")
                    )
                })?;
                (wv.walls, wv.med)
            }
            Some(delta) if a.motif.is_some() => {
                // The §22e motif layer: a tiling that carries no row for
                // the motif is a named refusal (never a silent fall-back
                // to the plain pipeline). Parse rejects unknown motifs,
                // so the carrier list here is never empty in practice.
                let motif = a.motif.as_deref().unwrap_or("");
                let wv = tess_tilings::medallion::weave::fused_weave_motif(
                    tiling,
                    &result.tiles,
                    &region,
                    delta,
                    motif,
                )
                .ok_or_else(|| {
                    format!(
                        "--motif {motif} is not carried by tiling '{}' (carriers: {})",
                        a.tiling,
                        tess_tilings::medallion::weave::motif_carriers(motif).join(", ")
                    )
                })?;
                (wv.walls, wv.med)
            }
            Some(delta) if a.medallion_weave => {
                let wv = tess_tilings::medallion::weave::fused_weave(
                    tiling,
                    &result.tiles,
                    &region,
                    delta,
                );
                (wv.walls, wv.med)
            }
            Some(delta) => (tess_core::strapwork::walls(&result.tiles, delta), None),
            None => (Vec::new(), None),
        }
    };
    // Certified-symmetry overlay (C5). Derived from the rendered patch when
    // the flag is on and the tiling is periodic; a silent no-op (None) on
    // aperiodic tilings, mirroring how --highlight-supertiles is a no-op on
    // flat tilings.
    let overlay = if a.symmetry_overlay {
        result.periodic.map(|p| {
            tess_core::symmetry::overlay::derive_overlay(
                &result.tiles,
                result.symmetry.group,
                p,
                region,
            )
        })
    } else {
        None
    };
    // Vertex-figure-class orbit dots (C1): derived purely from the
    // emitted tiles (no registry / symmetry data). Absent flag = no
    // dots, and the SVG is byte-identical to the C5 export.
    let orbits: Option<Vec<tess_core::svg::VertexOrbit>> = if a.vertex_orbits {
        Some(tess_core::svg::vertex_orbits(&result.tiles))
    } else {
        None
    };
    // The Landing B toggles bundle: both off (the default) is byte-identical
    // to the pre-Landing-B render through the delegating entries.
    let aperiodic = tess_core::svg::AperiodicToggles {
        highlight_reflected: a.highlight_reflected,
        large_tile_outline: a.large_tile_outline,
    };
    // Per-tile identity marks (C4): built through the tiling hook, so only
    // families that own a copy-identity model (the IH cards) place marks;
    // every other card emits an empty list, and `None` here is byte-identical
    // to the Landing B render.
    let marks: Option<Vec<tess_core::svg::TileMark>> = if a.tile_marks {
        Some(tiling.tile_marks(&result.tiles, &params))
    } else {
        None
    };
    // Prototile insets (D4): inside each parent tile, the outlines of its
    // substitution children, built through the tiling hook. Only the 14
    // shaped Nonperiodic cards place anything; every other card returns
    // an empty list, and `None` here is byte-identical to the C4 render.
    let insets: Option<Vec<tess_core::svg::InsetSpec>> = if a.prototile_insets {
        Some(tiling.prototile_insets(&result.tiles, &params))
    } else {
        None
    };
    // Decoration styles (Kaplan §3.7) replace the tiling render with
    // paper + decorated walls. The gates run on the view region itself:
    // the coverage contract keeps every unshared host edge (the source
    // of rim artefacts) outside it, so only genuine openings fail. The
    // hairline inset drops vertices that sit exactly on the region edge.
    let (svg, dual_n) = if a.strapwork_bands {
        // The islamic-scoped strapwork mode (M245): the fill style over the
        // wall map, faces painted with the 3-tone islamic palette as read
        // by `--palette` (classic — the shipped rule — invert, mono-ochre;
        // see `tess_core::svg::Palette`). The palette mode reaches no
        // other render: every non-classic mode is refused without this
        // carrier above. `band_w`
        // is fixed (band fills are empty under Fill, so --band-w would have
        // no effect; --band-w itself is already refused without --decoration,
        // which is mutually exclusive with --strapwork-bands). The honest
        // DecorationError for a never-clean card surfaces exactly like
        // `--decoration fill`: no SVG, exit 1 — never a silent 2-tone
        // fallback. (Mutual exclusivity with --decoration is validated
        // above, so `med` is None here unless --construction-lines is
        // set — under it the construction map rides the same
        // plan_decoration(Fill) path and the medallion gate context is
        // simply unused by the Fill style, whose gates run on the map
        // alone.)
        let plan = tess_core::strapwork::plan_decoration(
            &walls,
            a.band_w,
            tess_core::strapwork::Decoration::Fill,
            &region.padding(-1e-9),
        )
        .map_err(|e| e.to_string())?;
        (
            tess_core::svg::render_svg_decorated(&region, &plan, a.palette.face_paint()),
            0,
        )
    } else {
        match a.decoration {
        Some(style) => {
            let plan = match &med {
                None => tess_core::strapwork::plan_decoration(
                    &walls,
                    a.band_w,
                    style,
                    &region.padding(-1e-9),
                ),
                Some(m) => tess_core::strapwork::plan_decoration_medallion(
                    &walls,
                    a.band_w,
                    style,
                    &region.padding(-1e-9),
                    Some(&m.ctx()),
                ),
            }
            .map_err(|e| e.to_string())?;
            (tess_core::svg::render_svg_decorated(&region, &plan, tess_core::svg::FacePaint::TwoTone), 0)
        }
        None if a.dual_overlay => {
            render_dual_overlay(&a, &region, &result.tiles, &walls, &params)?
        }
        None => (
            if a.strap_lines {
                // The strap-line style (user ruling 2026-12-04): thin
                // boundary pen lines over the mode's own fills. Same
                // entry point family, off-state byte-identical — the
                // style switch is the only delta (see the tess-core
                // entry's contract).
                tess_core::svg::render_svg_with_walls_orbits_aperiodic_marks_insets_strap_lines(
                    &result.tiles,
                    &region,
                    a.mode,
                    &walls,
                    a.highlight_supertiles,
                    a.mirror,
                    overlay.as_ref(),
                    orbits.as_deref(),
                    aperiodic,
                    marks.as_deref(),
                    insets.as_deref(),
                    true,
                )
            } else {
                tess_core::svg::render_svg_with_walls_orbits_aperiodic_marks_insets(
                    &result.tiles,
                    &region,
                    a.mode,
                    &walls,
                    a.highlight_supertiles,
                    a.mirror,
                    overlay.as_ref(),
                    orbits.as_deref(),
                    aperiodic,
                    marks.as_deref(),
                    insets.as_deref(),
                )
            },
            0,
        ),
        }
    };
    std::fs::write(&a.out, svg).map_err(|e| format!("failed to write {}: {e}", a.out))?;
    if a.dual_overlay {
        println!("wrote {} ({} tiles, +{} dual)", a.out, result.tiles.len(), dual_n);
    } else {
        println!("wrote {} ({} tiles)", a.out, result.tiles.len());
    }
    Ok(())
}


// ---------------------------------------------------------------------------
// explore — the deterministic δ/θ sweep (docs/briefs/pic-explorer.md)
// ---------------------------------------------------------------------------

/// Parsed `tess-tui explore` arguments (no registry or filesystem access).
#[derive(Debug)]
struct ExploreArgs {
    tiling: String,
    out: Option<String>,
    csv: Option<String>,
    gallery: Option<String>,
    top_k: usize,
}

/// Parse + validate explore arguments. Pure: named errors, no registry,
/// no filesystem — registry/generation happens in [`explore`].
fn parse_explore(args: &[String]) -> Result<ExploreArgs, String> {
    let mut a = ExploreArgs {
        tiling: String::new(),
        out: None,
        csv: None,
        gallery: None,
        top_k: 10,
    };
    let mut i = 0;
    let next = |i: &mut usize| -> Result<String, String> {
        if *i >= args.len() {
            return Err(format!(
                "missing value for {}",
                args[(*i).saturating_sub(1)]
            ));
        }
        let v = args[*i].clone();
        *i += 1;
        Ok(v)
    };
    while i < args.len() {
        let key = args[i].as_str();
        i += 1;
        match key {
            "--tiling" => a.tiling = next(&mut i)?,
            "--out" => a.out = Some(next(&mut i)?),
            "--csv" => a.csv = Some(next(&mut i)?),
            "--gallery" => a.gallery = Some(next(&mut i)?),
            "--top-k" => {
                let v = next(&mut i)?;
                a.top_k = v.parse::<usize>().map_err(|_| "bad --top-k".to_string())?;
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    if a.tiling.is_empty() {
        return Err("--tiling is required (see `tess-tui list`)".into());
    }
    if a.top_k == 0 {
        return Err("--top-k must be >= 1".into());
    }
    Ok(a)
}

// --- JSON / CSV builders (pure string builders, byte-deterministic) ------

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 10-decimal formatting for every finite number in the output (byte-
/// deterministic across runs and platforms); non-finite → null.
fn json_f(x: f64) -> String {
    if x.is_finite() {
        format!("{:.10}", x)
    } else {
        "null".to_string()
    }
}

fn json_num(x: usize) -> String {
    x.to_string()
}

fn json_str_opt(x: &Option<String>) -> String {
    match x {
        Some(s) => json_str(s),
        None => "null".to_string(),
    }
}

fn json_bool_opt(x: Option<bool>) -> String {
    match x {
        Some(b) => b.to_string(),
        None => "null".to_string(),
    }
}

fn json_bool(x: bool) -> String {
    x.to_string()
}

fn json_degree_hist(hist: &std::collections::BTreeMap<usize, usize>) -> String {
    let inner: Vec<String> = hist.iter().map(|(d, n)| format!("{}: {}", json_str(&d.to_string()), json_num(*n))).collect();
    format!("{{{}}}", inner.join(", "))
}

fn json_envelope_angles(angles: &Option<Vec<f64>>) -> String {
    match angles {
        Some(list) => format!(
            "[{}]",
            list.iter().map(|a| json_f(*a)).collect::<Vec<_>>().join(", ")
        ),
        None => "null".to_string(),
    }
}

fn delta_row_json(row: &tess_tilings::sweep::DeltaRow) -> String {
    let f = &row.features;
    let validity = format!(
        "{{\"core_vertices\": {}, \"exit\": {}, \"corner\": {}, \"bad\": {}, \"straight2\": {}, \"joint\": {}}}",
        f.core_vertices, f.exit, f.corner, f.bad, f.straight2, f.joint
    );
    let wall_map = format!(
        "{{\"degree_hist\": {}, \"strand_count\": {}, \"face_count\": {}, \"min_face_area\": {}}}",
        json_degree_hist(&f.degree_hist), f.strand_count, f.face_count, json_f(f.min_face_area)
    );
    let geometry = format!(
        "{{\"total_wall_length\": {}, \"strap_density\": {}, \"crossing_count\": {}, \"min_crossing_angle_deg\": {}, \"crossing_density\": {}}}",
        json_f(f.total_wall_length), json_f(f.strap_density), f.crossing_count,
        json_f(f.min_crossing_angle_deg), json_f(f.crossing_density)
    );
    let symmetry = format!(
        "{{\"translation_invariant\": {}, \"translation_mismatch\": {}, \"mirror_invariant\": {}, \"rotation_invariant\": {}, \"note\": {}, \"fold_note\": {}}}",
        json_bool(f.translation_invariant),
        match f.translation_mismatch {
            usize::MAX => "null".to_string(),
            n => n.to_string(),
        },
        json_bool_opt(f.mirror_invariant),
        json_bool_opt(f.rotation_invariant),
        json_str(&f.symmetry_note),
        json_str_opt(&f.fold_note)
    );
    let feasibility = if f.generation_message.is_some() {
        format!("refused: {}", f.generation_message.as_deref().unwrap())
    } else {
        "ok".to_string()
    };
    let score = match row.score {
        Some(s) => json_f(s),
        None => "null".to_string(),
    };
    format!(
        "{{\"axis\": \"delta\", \"substrate_id\": {}, \"delta_deg\": {}, \"theta_offset_deg\": null, \"rank\": {}, \"score\": {}, \"feasibility\": {}, \"envelope_member\": {}, \"envelope_angles\": {}, \"closure_violation\": {}, \"generation_message\": {}, \"validity\": {}, \"wall_map\": {}, \"geometry\": {}, \"symmetry\": {}}}",
        json_str(&row.substrate_id),
        json_f(row.delta_deg),
        row.rank,
        score,
        json_str(&feasibility),
        match f.envelope_member {
            Some(true) => "true".to_string(),
            Some(false) => "false".to_string(),
            None => "null".to_string(),
        },
        json_envelope_angles(&f.envelope_angles),
        json_str_opt(&f.closure_violation),
        match &f.generation_message {
            Some(m) => json_str(m),
            None => "null".to_string(),
        },
        validity,
        wall_map,
        geometry,
        symmetry
    )
}

fn theta_row_json(row: &tess_tilings::sweep::ThetaRow) -> String {
    let f = &row.features;
    let feasibility = match &f.feasibility_reason {
        Some(reason) => format!("refused: {reason}"),
        None => {
            if f.partition_complete {
                "ok".to_string()
            } else {
                "incomplete_partition".to_string()
            }
        }
    };
    let score = match row.score {
        Some(s) => json_f(s),
        None => "null".to_string(),
    };
    format!(
        "{{\"axis\": \"theta\", \"substrate_id\": {}, \"delta_deg\": null, \"theta_offset_deg\": {}, \"rank\": {}, \"score\": {}, \"feasibility\": {}, \"motifs\": {}, \"partition_complete\": {}, \"max_partition_error\": {}, \"n_cells\": {}, \"min_face_area\": {}, \"total_area\": {}, \"symmetry\": {}, \"feasibility_reason\": {}}}",
        json_str(&row.substrate_id),
        json_f(row.theta_offset_deg),
        row.rank,
        score,
        json_str(&feasibility),
        json_str(&f.motifs),
        json_bool(f.partition_complete),
        json_f(f.max_partition_error),
        f.n_cells,
        json_f(f.min_face_area),
        json_f(f.total_area),
        json_str(&f.symmetry),
        json_str_opt(&f.feasibility_reason)
    )
}

/// The full leaderboard document (byte-deterministic): the fixed
/// region, the documented scores, the sort contract, then both axes.
fn leaderboard_json(outcome: &tess_tilings::sweep::SweepOutcome) -> String {
    let delta_json: Vec<String> = outcome.delta_rows.iter().map(delta_row_json).collect();
    let theta_json: Vec<String> = outcome.theta_rows.iter().map(theta_row_json).collect();
    let refused = outcome
        .delta_rows
        .iter()
        .filter(|r| r.score.is_none())
        .count()
        + outcome
            .theta_rows
            .iter()
            .filter(|r| r.score.is_none())
            .count();
    let closure_violations = outcome
        .delta_rows
        .iter()
        .filter(|r| r.features.closure_violation.is_some())
        .count();
    format!(
        "{{\"schema\": \"pic-explorer-leaderboard/v1\", \"substrate\": {}, \"region\": {{\"min\": [{}, {}], \"max\": [{}, {}]}}, \"sort\": {{\"delta\": \"score asc, delta_deg asc (refused sink, rank 0)\", \"theta\": \"score asc, theta_offset_deg asc (refused sink, rank 0)\"}}, \"score_formula_delta\": \"1000 * (not an envelope member) + 100 * bad + 10 * (exit + corner) + 1/(min_face_area + 1e-9) + 10 * (1 - translation_invariant) + 0.5 * (1 - mirror_invariant, when checked) + 0.5 * (1 - rotation_invariant, when checked); sliver >= 10 when no faces\", \"score_formula_theta\": \"1e6 * (not partition_complete) + 1/(min_face_area + 1e-9)\", \"refused_count\": {}, \"closure_violation_count\": {}, \"delta_rows\": [{}], \"theta_rows\": [{}]}}",
        json_str(&outcome.substrate_id),
        json_f(tess_tilings::sweep::REGION.min.x),
        json_f(tess_tilings::sweep::REGION.min.y),
        json_f(tess_tilings::sweep::REGION.max.x),
        json_f(tess_tilings::sweep::REGION.max.y),
        refused,
        closure_violations,
        delta_json.join(", "),
        theta_json.join(", ")
    )
}

/// Escape a CSV field: wrap in quotes if it contains a comma, quote or
/// newline (inner quotes doubled) — everything else passes through.
fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_f(x: f64) -> String {
    if x.is_finite() {
        format!("{:.10}", x)
    } else {
        String::new()
    }
}

/// One flat row per leaderboard row (null cells for the non-applicable
/// axis). Deterministic byte-for-byte across runs.
fn leaderboard_csv(outcome: &tess_tilings::sweep::SweepOutcome) -> String {
    let mut out = String::from(
        "substrate_id,axis,delta_deg,theta_offset_deg,score,rank,feasibility,closure_envelope_member,closure_violation,core_vertices,exit,corner,bad,straight2,joint,strand_count,face_count,min_face_area,total_wall_length,strap_density,crossing_count,min_crossing_angle_deg,crossing_density,translation_invariant,translation_mismatch,mirror_invariant,rotation_invariant,symmetry,partition_complete,max_partition_error,n_cells,total_area,motifs,degree_hist\n",
    );
    for row in &outcome.delta_rows {
        let f = &row.features;
        let feasibility = if f.generation_message.is_some() {
            format!("refused: {}", f.generation_message.as_deref().unwrap())
        } else {
            "ok".to_string()
        };
        let env = match f.envelope_member {
            Some(true) => "true".to_string(),
            Some(false) => "false".to_string(),
            None => "".to_string(),
        };
        let mismatch = if f.translation_mismatch == usize::MAX {
            String::new()
        } else {
            f.translation_mismatch.to_string()
        };
        let cells = vec![
            csv_field(&row.substrate_id),
            "delta".to_string(),
            csv_f(row.delta_deg),
            String::new(),
            row.score.map(csv_f).unwrap_or_default(),
            row.rank.to_string(),
            csv_field(&feasibility),
            env,
            f.closure_violation.as_deref().map(csv_field).unwrap_or_default(),
            f.core_vertices.to_string(),
            f.exit.to_string(),
            f.corner.to_string(),
            f.bad.to_string(),
            f.straight2.to_string(),
            f.joint.to_string(),
            f.strand_count.to_string(),
            f.face_count.to_string(),
            csv_f(f.min_face_area),
            csv_f(f.total_wall_length),
            csv_f(f.strap_density),
            f.crossing_count.to_string(),
            csv_f(f.min_crossing_angle_deg),
            csv_f(f.crossing_density),
            f.translation_invariant.to_string(),
            mismatch,
            f.mirror_invariant.map(|b| b.to_string()).unwrap_or_default(),
            f.rotation_invariant.map(|b| b.to_string()).unwrap_or_default(),
            csv_field(&f.symmetry_note),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            csv_field(
                &f.degree_hist
                    .iter()
                    .map(|(d, n)| format!("{d}:{n}"))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        ];
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    for row in &outcome.theta_rows {
        let f = &row.features;
        let feasibility = match &f.feasibility_reason {
            Some(reason) => format!("refused: {reason}"),
            None => {
                if f.partition_complete {
                    "ok".to_string()
                } else {
                    "incomplete_partition".to_string()
                }
            }
        };
        let cells = vec![
            csv_field(&row.substrate_id),
            "theta".to_string(),
            String::new(),
            csv_f(row.theta_offset_deg),
            row.score.map(csv_f).unwrap_or_default(),
            row.rank.to_string(),
            csv_field(&feasibility),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            csv_field(&f.symmetry),
            f.partition_complete.to_string(),
            csv_f(f.max_partition_error),
            f.n_cells.to_string(),
            csv_f(f.total_area),
            csv_field(&f.motifs),
            String::new(),
        ];
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

/// Render the top-`top_k` gallery rows into `dir`, one SVG per row:
/// δ rows via the decoration-first gallery, θ rows via the cell render.
/// Refused rows are skipped with a note. Returns the number of SVGs written.
fn explore_write_gallery(
    outcome: &tess_tilings::sweep::SweepOutcome,
    dir: &str,
    top_k: usize,
) -> Result<(usize, usize), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("failed to create gallery dir {dir}: {e}"))?;
    let mut written = 0usize;
    let mut skipped = 0usize;
    let mut delta_scored: Vec<&tess_tilings::sweep::DeltaRow> = outcome
        .delta_rows
        .iter()
        .filter(|r| r.rank > 0)
        .collect();
    delta_scored.sort_by(|a, b| a.rank.cmp(&b.rank));
    for row in delta_scored.into_iter().take(top_k) {
        let name = format!("{}-d{:.1}-r{}.svg", row.substrate_id, row.delta_deg, row.rank);
        let path = std::path::Path::new(dir).join(name);
        let svg = tess_tilings::sweep::delta_gallery_svg(
            &outcome.delta_tiles,
            &tess_tilings::sweep::REGION,
            row.delta_deg,
        );
        std::fs::write(&path, svg).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        written += 1;
    }
    let refused_delta = outcome
        .delta_rows
        .iter()
        .filter(|r| r.rank == 0)
        .count();
    skipped += refused_delta;
    let mut theta_scored: Vec<&tess_tilings::sweep::ThetaRow> = outcome
        .theta_rows
        .iter()
        .filter(|r| r.rank > 0)
        .collect();
    theta_scored.sort_by(|a, b| a.rank.cmp(&b.rank));
    for row in theta_scored.into_iter().take(top_k) {
        let name = format!(
            "{}-t{:.1}-r{}.svg",
            row.substrate_id, row.theta_offset_deg, row.rank
        );
        let path = std::path::Path::new(dir).join(name);
        match tess_tilings::sweep::theta_gallery_svg(&row.substrate_id, row.theta_offset_deg) {
            Ok(svg) => {
                std::fs::write(&path, svg).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
                written += 1;
            }
            Err(_) => skipped += 1,
        }
    }
    let refused_theta = outcome
        .theta_rows
        .iter()
        .filter(|r| r.rank == 0)
        .count();
    skipped += refused_theta;
    Ok((written, skipped))
}

fn explore(args: &[String]) -> Result<(), String> {
    let a = parse_explore(args)?;
    let registry = tess_tilings::registry();
    let tiling = registry
        .get(&a.tiling)
        .ok_or_else(|| format!("unknown tiling: {}", a.tiling))?;
    let outcome = tess_tilings::sweep::run_sweep(tiling, &tess_tilings::sweep::REGION);

    let json = leaderboard_json(&outcome);
    let csv_text = leaderboard_csv(&outcome);

    if let Some(out) = &a.out {
        std::fs::write(out, &json).map_err(|e| format!("failed to write {out}: {e}"))?;
        println!("wrote {out} ({} rows)", outcome.delta_rows.len() + outcome.theta_rows.len());
    } else {
        print!("{}", json);
    }
    if let Some(csv_path) = &a.csv {
        std::fs::write(csv_path, &csv_text).map_err(|e| format!("failed to write {csv_path}: {e}"))?;
        println!("wrote {csv_path}");
    }
    if let Some(dir) = &a.gallery {
        let (written, skipped) = explore_write_gallery(&outcome, dir, a.top_k)?;
        println!("wrote {} gallery SVG(s) into {dir} ({skipped} refused row(s) skipped)", written);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// theta — the whole-search v2 leaderboard emission (docs/USAGE.md `theta`)
// ---------------------------------------------------------------------------

/// Parsed `tess-tui theta` arguments (no registry or filesystem access
/// at parse time; the subcommand takes no search-shaping flags — the
/// banked document covers the whole search, and a CLI filter would need
/// a schema trace that does not exist in the v2 document).
#[derive(Debug)]
struct ThetaArgs {
    /// `--out PATH`: write the v2 leaderboard JSON to PATH instead of
    /// printing it to stdout.
    out: Option<String>,
}

/// Parse + validate theta arguments. Pure: named errors, no registry,
/// no filesystem — the search runs in [`theta`].
fn parse_theta(args: &[String]) -> Result<ThetaArgs, String> {
    let mut a = ThetaArgs { out: None };
    let mut i = 0;
    let next = |i: &mut usize| -> Result<String, String> {
        if *i >= args.len() {
            return Err(format!(
                "missing value for {}",
                args[(*i).saturating_sub(1)]
            ));
        }
        let v = args[*i].clone();
        *i += 1;
        Ok(v)
    };
    while i < args.len() {
        let key = args[i].as_str();
        i += 1;
        match key {
            "--out" | "-o" => a.out = Some(next(&mut i)?),
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(a)
}

/// The v2 leaderboard document via the LANDED caller-computed path —
/// `run_search` → `run_refinement` → `leaderboard_json_v2_with` — the
/// exact call order of the landed V2_BUNDLE probe (the module-test
/// bundle and the landed two-run test). NOT `leaderboard_json_v2`
/// (which re-runs the refinement internally — the module-test-only
/// entry): the CLI must mirror the banked-document probe call order so
/// byte-identity with the banked artifact holds by construction. No
/// RNG, no time, no filesystem in the search itself.
fn theta_v2_document() -> (String, usize) {
    use tess_tilings::theta_search::{
        leaderboard_json_v2_with, run_refinement, run_search, CONTACT_CHECK_IDS,
    };
    let outcome = run_search(&CONTACT_CHECK_IDS, &tess_tilings::sweep::REGION);
    let refined = run_refinement(&outcome, &tess_tilings::sweep::REGION);
    let refined_n = refined.len();
    (leaderboard_json_v2_with(&outcome, &refined), refined_n)
}

/// `tess-tui theta` — run the whole-search θ-search (the two contact
/// substrates plus both hankin freedom axes: two-point and motif-θ) and
/// emit the `theta-search-leaderboard/v2` document to stdout (or
/// `--out PATH`). Modeled on `explore`; byte-deterministic across runs.
fn theta(args: &[String]) -> Result<(), String> {
    let a = parse_theta(args)?;
    let (json, refined_n) = theta_v2_document();
    match &a.out {
        Some(out) => {
            std::fs::write(out, &json).map_err(|e| format!("failed to write {out}: {e}"))?;
            println!("wrote {out} ({refined_n} refined rows)");
        }
        None => print!("{json}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests_shared {
    use std::sync::OnceLock;

    use tess_tilings::sweep::{run_sweep, REGION, SweepOutcome};

    /// Shared, process-wide `run_sweep("square", REGION)` outcome.
    /// The outcome is pure (registry + classification, no test state),
    /// so every direct-`run_sweep` test shares it: the expensive
    /// ~28 s sweep is paid once per test binary instead of once per
    /// test. All consumers read it read-only.
    static SHARED_OUTCOME: OnceLock<SweepOutcome> = OnceLock::new();

    pub(crate) fn shared_outcome() -> &'static SweepOutcome {
        SHARED_OUTCOME.get_or_init(|| {
            let reg = tess_tilings::registry();
            let tiling = reg.get("square").expect("square registered");
            run_sweep(tiling, &REGION)
        })
    }
}

#[cfg(test)]
mod tests_explore {
    use super::tests_shared::shared_outcome;
    use super::{explore, leaderboard_json, parse_explore};

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn explore_parse_requires_tiling() {
        let err = parse_explore(&args(&["--top-k", "3"])).unwrap_err();
        assert!(err.contains("--tiling is required"));
    }

    #[test]
    fn explore_parse_rejects_bad_top_k() {
        let err = parse_explore(&args(&["--tiling", "square", "--top-k", "0"])).unwrap_err();
        assert!(err.contains("--top-k"));
        let err = parse_explore(&args(&["--tiling", "square", "--top-k", "x"])).unwrap_err();
        assert!(err.contains("--top-k"));
    }

    #[test]
    fn explore_parse_rejects_unknown_option() {
        let err = parse_explore(&args(&["--tiling", "square", "--bogus"])).unwrap_err();
        assert!(err.contains("unknown option --bogus"));
    }

    #[test]
    fn explore_rejects_unknown_tiling() {
        let err = explore(&args(&["--tiling", "no-such-tiling"])).unwrap_err();
        assert!(err.contains("unknown tiling: no-such-tiling"));
    }

    #[test]
    fn explore_leaderboard_is_byte_deterministic() {
        let outcome = shared_outcome();
        let a = leaderboard_json(outcome);
        let b = leaderboard_json(outcome);
        assert_eq!(a, b);
        assert!(a.contains("\"schema\": \"pic-explorer-leaderboard/v1\""));
    }

    #[test]
    fn explore_two_runs_produce_identical_bytes() {
        let tmp = std::env::temp_dir();
        let name = std::process::id().to_string();
        let json_a = tmp.join(format!("tess_explore_a_{name}.json"));
        let json_b = tmp.join(format!("tess_explore_b_{name}.json"));
        let csv_a = tmp.join(format!("tess_explore_a_{name}.csv"));
        let csv_b = tmp.join(format!("tess_explore_b_{name}.csv"));
        let dir_a = tmp.join(format!("tess_explore_gallery_a_{name}"));
        let dir_b = tmp.join(format!("tess_explore_gallery_b_{name}"));
        // PERF (M312, test-only): the two independent explore runs
        // execute concurrently in scoped threads — each builds its own
        // FRESH registry + sweep (explore calls run_sweep directly; the
        // M304 cache is untouched) and writes its own output files, so
        // the two-run byte-identity contract is preserved exactly. The
        // byte/file comparisons below stay on this thread.
        let argv_a = vec![
            "--tiling".to_string(),
            "square".to_string(),
            "--out".to_string(),
            json_a.to_string_lossy().to_string(),
            "--csv".to_string(),
            csv_a.to_string_lossy().to_string(),
            "--gallery".to_string(),
            dir_a.to_string_lossy().to_string(),
            "--top-k".to_string(),
            "3".to_string(),
        ];
        let argv_b = vec![
            "--tiling".to_string(),
            "square".to_string(),
            "--out".to_string(),
            json_b.to_string_lossy().to_string(),
            "--csv".to_string(),
            csv_b.to_string_lossy().to_string(),
            "--gallery".to_string(),
            dir_b.to_string_lossy().to_string(),
            "--top-k".to_string(),
            "3".to_string(),
        ];
        std::thread::scope(|s| {
            let ha = s.spawn(move || explore(&argv_a).expect("explore run A succeeds"));
            let hb = s.spawn(move || explore(&argv_b).expect("explore run B succeeds"));
            ha.join().expect("explore run A thread");
            hb.join().expect("explore run B thread");
        });
        assert_eq!(std::fs::read(&json_a).unwrap(), std::fs::read(&json_b).unwrap(), "JSON bytes");
        assert_eq!(std::fs::read(&csv_a).unwrap(), std::fs::read(&csv_b).unwrap(), "CSV bytes");
        let mut a_files: Vec<_> = std::fs::read_dir(&dir_a).unwrap().map(|e| e.unwrap().file_name()).collect();
        let mut b_files: Vec<_> = std::fs::read_dir(&dir_b).unwrap().map(|e| e.unwrap().file_name()).collect();
        a_files.sort();
        b_files.sort();
        assert_eq!(a_files, b_files, "gallery file sets match");
        assert!(!a_files.is_empty(), "gallery must write at least one SVG");
        for f in &a_files {
            assert_eq!(
                std::fs::read(dir_a.join(f)).unwrap(),
                std::fs::read(dir_b.join(f)).unwrap(),
                "gallery bytes for {:?}",
                f
            );
        }
        let _ = std::fs::remove_dir_all(&dir_a);
        let _ = std::fs::remove_dir_all(&dir_b);
        let _ = std::fs::remove_file(&json_a);
        let _ = std::fs::remove_file(&json_b);
        let _ = std::fs::remove_file(&csv_a);
        let _ = std::fs::remove_file(&csv_b);
    }
}

// Doc-vs-code coupling pins for docs/USAGE.md's explore section (the
// audit-X doc-vs-code checks made permanent). Each claim in the explore
// section (flags, defaults, region, grids, schema key, row contract)
// is extracted from the doc — zero-or-one match per anchor, failures
// naming the file + line + claim — and compared against the live parse
// layer, the sweep constants, the leaderboard builder, or the gallery
// writer. No CLI process spawn, no interactive TUI; purely test-only.
#[cfg(test)]
mod tests_explore_contract {
    use super::tests_shared::shared_outcome;
    use super::{explore_write_gallery, leaderboard_json, parse_explore};
    use tess_tilings::sweep::{
        DeltaRow, DELTA_GRID, REGION, SweepFeatures, SweepOutcome, ThetaFeatures, ThetaRow,
        THETA_AXIS_IDS, THETA_GRID,
    };

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn usage_doc() -> String {
        // Baked into the binary at compile time (include_str!) — the doc and the
        // compiled pins share one commit; a docs/USAGE.md change forces a
        // recompile, closing the mid-suite doc/binary race window.
        include_str!("../../../docs/USAGE.md").to_string()
    }

    /// The unique byte position of `anchor`; else panic loudly.
    fn unique_anchor(text: &str, anchor: &str, what: &str) -> usize {
        let positions: Vec<usize> = text.match_indices(anchor).map(|(i, _)| i).collect();
        match positions.len() {
            0 => panic!("{what}: anchor missing: {anchor:?}"),
            1 => positions[0],
            n => panic!("{what}: anchor ambiguous ({n} matches): {anchor:?}"),
        }
    }

    /// 1-based line number of the anchor at `pos`.
    fn anchor_line(text: &str, pos: usize) -> usize {
        text[..pos].chars().filter(|&c| c == '\n').count() + 1
    }

    /// Whitespace-normalized single line containing `pos`.
    fn line_region(text: &str, pos: usize) -> String {
        let start = text[..pos].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let end = text[pos..].find('\n').map(|i| pos + i).unwrap_or(text.len());
        text[start..end]
            .chars()
            .map(|c| if c.is_whitespace() { ' ' } else { c })
            .collect()
    }

    /// The parsed digit run immediately following `marker` on `line`.
    fn digits_after(line: &str, marker: &str, what: &str) -> usize {
        let i = line
            .find(marker)
            .unwrap_or_else(|| panic!("{what}: marker {marker:?} missing on the anchor's line"));
        let after = &line[i + marker.len()..];
        let mut digits = String::new();
        for c in after.chars() {
            if c.is_ascii_digit() {
                digits.push(c);
            } else if !digits.is_empty() {
                break;
            }
        }
        digits.parse().unwrap_or_else(|_| panic!("{what}: no digit after {marker:?}"))
    }

    /// The parsed digit run immediately preceding `suffix` on `line`.
    fn digits_before(line: &str, suffix: &str, what: &str) -> usize {
        let i = line
            .find(suffix)
            .unwrap_or_else(|| panic!("{what}: suffix {suffix:?} missing on the anchor's line"));
        let mut digits = String::new();
        for c in line[..i].chars().rev() {
            if c.is_ascii_digit() {
                digits.push(c);
            } else if !digits.is_empty() {
                break;
            }
        }
        let digits: String = digits.chars().rev().collect();
        digits
            .parse()
            .unwrap_or_else(|_| panic!("{what}: no number before {suffix:?}"))
    }

    /// The (line number, whitespace-normalized line) of a unique anchor,
    /// with a failure message naming the file + line + claim.
    fn anchor_line_for(text: &str, anchor: &str, claim: &str) -> (usize, String) {
        let pos = unique_anchor(text, anchor, &format!("docs/USAGE.md: {claim}"));
        (anchor_line(text, pos), line_region(text, pos))
    }

    /// Split a table line into trimmed cells; cells[1] = flag, cells[2] =
    /// default, cells[3] = meaning.
    fn table_cells(line: &str, what: &str) -> Vec<String> {
        let cells: Vec<String> = line.split('|').map(|c| c.trim().to_string()).collect();
        assert!(
            cells.len() >= 4,
            "{what}: expected flag|default|meaning in {line:?}"
        );
        cells
    }

    /// Resolve a table-row anchor and return (line_no, line, cells).
    /// The 4th element (offset) is unused; the caller keeps the pieces
    /// it needs.
    fn explore_table_row(text: &str, anchor: &str, claim: &str) -> (usize, String, Vec<String>) {
        let (line_no, line) = anchor_line_for(text, anchor, claim);
        let cells = table_cells(&line, &format!("docs/USAGE.md line {line_no} ({claim})"));
        (line_no, line, cells)
    }

    // ---- flag set ------------------------------------------------------

    /// The explore table documents exactly the five flags the parse layer
    /// accepts — every documented flag parses; an unknown option errors.
    #[test]
    fn usage_explore_flag_set_matches_code() {
        let doc = usage_doc();
        let rows = [
            ("any registered substrate", "--tiling"),
            ("write the leaderboard JSON to PATH instead of printing it", "--out"),
            ("write a flat CSV variant", "--csv"),
            ("one SVG per top-`--top-k` ranked row", "--gallery"),
            ("must be ≥ 1", "--top-k"),
        ];
        for (anchor, flag) in rows {
            let (line_no, _line, cells) =
                explore_table_row(&doc, anchor, "docs/USAGE.md: explore flag-set pin");
            let doc_flag = cells[1]
                .trim_start_matches('`')
                .trim_end_matches('`')
                .split(' ')
                .next()
                .unwrap()
                .to_string();
            assert_eq!(
                doc_flag, flag,
                "docs/USAGE.md line {line_no} (flag set: explore row {flag}): documented flag {doc_flag:?}"
            );
        }
        // Each documented flag parses successfully (with a valid tiling).
        for (flag, value) in [
            ("--out", "x"),
            ("--csv", "x"),
            ("--gallery", "x"),
            ("--top-k", "1"),
        ] {
            let argv = args(&["--tiling", "square", flag, value]);
            parse_explore(&argv)
                .unwrap_or_else(|e| panic!("docs/USAGE.md: {flag} must parse ({e})"));
        }
        let argv = args(&["--tiling", "square", "--bogus"]);
        let err = parse_explore(&argv).unwrap_err();
        assert!(
            err.contains("unknown option --bogus"),
            "unknown option must be a named parse error, got {err:?}"
        );
    }

    /// `--tiling ID` is documented as required; the parse layer rejects a
    /// missing `--tiling` with a named error.
    #[test]
    fn usage_tiling_is_required_matches_doc() {
        let doc = usage_doc();
        let (line_no, _line, cells) =
            explore_table_row(&doc, "any registered substrate", "docs/USAGE.md: --tiling required pin");
        assert!(
            cells[2].contains("required"),
            "docs/USAGE.md line {line_no} (--tiling required): default cell {:?} should say required",
            cells[2]
        );
        let err = parse_explore(&args(&["--top-k", "3"])).unwrap_err();
        assert!(
            err.contains("--tiling"),
            "docs/USAGE.md line {line_no} (--tiling required): named error expected, got {err:?}"
        );
    }

    /// `--out` documents a stdout default; the parse layer leaves `out`
    /// as None (the CLI prints the JSON to stdout in that case).
    #[test]
    fn usage_out_default_is_stdout_matches_doc() {
        let doc = usage_doc();
        let (line_no, _line, cells) = explore_table_row(
            &doc,
            "write the leaderboard JSON to PATH instead of printing it",
            "docs/USAGE.md: --out default pin",
        );
        assert!(
            cells[2].contains("stdout"),
            "docs/USAGE.md line {line_no} (--out default): default cell {:?} should say stdout",
            cells[2]
        );
        let a = parse_explore(&args(&["--tiling", "square"]))
            .expect("parse_explore accepts a bare --tiling");
        assert!(
            a.out.is_none(),
            "docs/USAGE.md line {line_no} (--out default stdout): parsed out should be None (stdout), got {:?}",
            a.out
        );
    }

    /// `--csv` and `--gallery` are documented as defaults-off; the parse
    /// layer leaves both as None by default.
    #[test]
    fn usage_csv_gallery_default_off_matches_doc() {
        let doc = usage_doc();
        let (line_no, _line, cells) = explore_table_row(
            &doc,
            "write a flat CSV variant",
            "docs/USAGE.md: --csv default pin",
        );
        assert!(
            cells[2].contains("off"),
            "docs/USAGE.md line {line_no} (--csv default): default cell {:?} should say off",
            cells[2]
        );
        let (line_no2, _line2, cells2) = explore_table_row(
            &doc,
            "one SVG per top-`--top-k` ranked row",
            "docs/USAGE.md: --gallery default pin",
        );
        assert!(
            cells2[2].contains("off"),
            "docs/USAGE.md line {line_no2} (--gallery default): default cell {:?} should say off",
            cells2[2]
        );
        let a = parse_explore(&args(&["--tiling", "square"]))
            .expect("parse_explore accepts a bare --tiling");
        assert!(
            a.csv.is_none() && a.gallery.is_none(),
            "docs/USAGE.md lines {line_no}/{line_no2} (--csv/--gallery default off): expected both None, got {:?}/{:?}",
            a.csv,
            a.gallery
        );
    }

    /// `--top-k` documents default 10 and a must-be-≥ 1 constraint; the
    /// parse layer parses the default, rejects 0/non-numeric with named
    /// errors, and accepts 1.
    #[test]
    fn usage_top_k_default_and_constraint_match_code() {
        let doc = usage_doc();
        let (line_no, line, cells) =
            explore_table_row(&doc, "must be ≥ 1", "docs/USAGE.md: --top-k default/constraint pin");
        let doc_default: usize = cells[2].parse().unwrap_or_else(|_| {
            panic!(
                "docs/USAGE.md line {line_no} (--top-k default): default cell {:?} not parseable",
                cells[2]
            )
        });
        assert!(
            line.contains("must be ≥ 1"),
            "docs/USAGE.md line {line_no} (--top-k constraint): row {line:?} should state >= 1"
        );
        let a = parse_explore(&args(&["--tiling", "square"]))
            .expect("parse_explore accepts a bare --tiling");
        assert_eq!(
            a.top_k, doc_default,
            "docs/USAGE.md line {line_no} (--top-k default): documented {doc_default} vs parsed {}",
            a.top_k
        );
        let err0 = parse_explore(&args(&["--tiling", "square", "--top-k", "0"])).unwrap_err();
        assert!(
            err0.contains("--top-k"),
            "docs/USAGE.md line {line_no} (--top-k constraint): 0 must be a named error, got {err0:?}"
        );
        let errx = parse_explore(&args(&["--tiling", "square", "--top-k", "x"])).unwrap_err();
        assert!(
            errx.contains("--top-k"),
            "docs/USAGE.md line {line_no} (--top-k constraint): non-numeric must be a named error, got {errx:?}"
        );
        let one = parse_explore(&args(&["--tiling", "square", "--top-k", "1"]))
            .expect("--top-k 1 parses");
        assert_eq!(
            one.top_k, 1,
            "docs/USAGE.md line {line_no} (--top-k constraint): 1 must parse as the documented minimum"
        );
    }

    // ---- region --------------------------------------------------------

    /// The region is documented as fixed at 20×20 world units centered on
    /// the origin (±10); the sweep constant must match.
    #[test]
    fn usage_region_claim_matches_region() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(
            &doc,
            "20×20 world units centered on the origin",
            "docs/USAGE.md: region pin",
        );
        let doc_size: usize = digits_before(
            &line,
            "×20 world units",
            &format!("docs/USAGE.md line {line_no} (region size)"),
        );
        let doc_half: usize = digits_after(
            &line,
            "±",
            &format!("docs/USAGE.md line {line_no} (region half-width)"),
        );
        assert_eq!(
            REGION.min.x,
            -(doc_half as f64),
            "docs/USAGE.md line {line_no} (region): min.x should be -{doc_half}, got {}",
            REGION.min.x
        );
        assert_eq!(
            REGION.max.x,
            doc_half as f64,
            "docs/USAGE.md line {line_no} (region): max.x should be {doc_half}, got {}",
            REGION.max.x
        );
        assert_eq!(
            REGION.max.x - REGION.min.x,
            doc_size as f64,
            "docs/USAGE.md line {line_no} (region): width should be {doc_size}, got {}",
            REGION.max.x - REGION.min.x
        );
        assert_eq!(
            REGION.max.y - REGION.min.y,
            doc_size as f64,
            "docs/USAGE.md line {line_no} (region): height should be {doc_size}, got {}",
            REGION.max.y - REGION.min.y
        );
    }

    // ---- grids ----------------------------------------------------------

    /// The δ axis is documented as the 17-point base grid, multiples of
    /// 5° from 5° to 85°; the DELTA_GRID constant must match.
    #[test]
    fn usage_delta_grid_claim_matches_constant() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(&doc, "17-point base grid", "docs/USAGE.md: δ grid pin");
        let doc_n: usize = digits_before(
            &line,
            "-point",
            &format!("docs/USAGE.md line {line_no} (δ grid size)"),
        );
        let step: usize = digits_after(
            &line,
            "multiples of ",
            &format!("docs/USAGE.md line {line_no} (δ grid step)"),
        );
        let start: usize = digits_after(
            &line,
            "from ",
            &format!("docs/USAGE.md line {line_no} (δ grid start)"),
        );
        let end: usize = digits_after(
            &line,
            "to ",
            &format!("docs/USAGE.md line {line_no} (δ grid end)"),
        );
        assert_eq!(
            DELTA_GRID.len(),
            doc_n,
            "docs/USAGE.md line {line_no} (δ grid size): doc says {doc_n} points, constant has {}",
            DELTA_GRID.len()
        );
        assert_eq!(
            DELTA_GRID[0],
            start as f64,
            "docs/USAGE.md line {line_no} (δ grid start): doc says {start}°, constant starts at {}°",
            DELTA_GRID[0]
        );
        assert_eq!(
            DELTA_GRID[DELTA_GRID.len() - 1],
            end as f64,
            "docs/USAGE.md line {line_no} (δ grid end): doc says {end}°, constant ends at {}°",
            DELTA_GRID[DELTA_GRID.len() - 1]
        );
        for w in DELTA_GRID.windows(2) {
            assert_eq!(
                w[1] - w[0],
                step as f64,
                "docs/USAGE.md line {line_no} (δ grid step): doc says step {step}°, found step {}° ({w:?})",
                w[1] - w[0]
            );
        }
    }

    /// The θ axis is documented as 7 rows per substrate, offsets from
    /// −15° to +15°, on the two classic hankin substrates; the constants
    /// must match.
    #[test]
    fn usage_theta_grid_and_substrates_match_constants() {
        let doc = usage_doc();
        let (line_no, line) =
            anchor_line_for(&doc, "7 rows per substrate", "docs/USAGE.md: θ grid pin");
        let doc_n: usize = digits_before(
            &line,
            "rows per substrate",
            &format!("docs/USAGE.md line {line_no} (θ grid size)"),
        );
        assert!(line.contains("−15°"), "docs/USAGE.md line {line_no}: line should state start −15°");
        assert!(line.contains("+15°"), "docs/USAGE.md line {line_no}: line should state end +15°");
        assert!(
            line.contains("hankin-4-8-8-motifs") && line.contains("hankin-3-12-12"),
            "docs/USAGE.md line {line_no}: line should name the two hankin substrates"
        );
        assert_eq!(
            THETA_GRID.len(),
            doc_n,
            "docs/USAGE.md line {line_no} (θ grid size): doc says {doc_n} rows, constant has {}",
            THETA_GRID.len()
        );
        assert_eq!(THETA_GRID[0], -15.0, "docs/USAGE.md line {line_no} (θ grid start): {:?}", THETA_GRID[0]);
        assert_eq!(THETA_GRID[THETA_GRID.len() - 1], 15.0, "docs/USAGE.md line {line_no} (θ grid end): {:?}", THETA_GRID[THETA_GRID.len() - 1]);
        assert_eq!(
            THETA_AXIS_IDS,
            ["hankin-4-8-8-motifs", "hankin-3-12-12"],
            "docs/USAGE.md line {line_no} (θ substrates): θ-axis ids must be the documented two"
        );
    }

    // ---- schema + determinism ------------------------------------------

    /// The output is documented as a `pic-explorer-leaderboard/v1` JSON
    /// document, byte-deterministic across runs; the leaderboard builder
    /// must emit that schema key and produce identical bytes across calls.
    #[test]
    fn usage_schema_key_and_determinism_match_code() {
        let doc = usage_doc();
        let (line_no, line) =
            anchor_line_for(&doc, "pic-explorer-leaderboard/v1", "docs/USAGE.md: schema key pin");
        let schema = line
            .split('`')
            .find(|s| s.contains("pic-explorer-leaderboard"))
            .expect("docs/USAGE.md: schema segment between backticks")
            .trim()
            .to_string();
        assert!(
            line.contains("byte-deterministic"),
            "docs/USAGE.md line {line_no} (byte-determinism): line should claim byte-determinism"
        );
        let outcome = shared_outcome();
        let a = leaderboard_json(outcome);
        let b = leaderboard_json(outcome);
        assert_eq!(
            a, b,
            "docs/USAGE.md line {line_no} (byte-determinism): two leaderboard_json calls diverged"
        );
        assert!(
            a.contains(&format!("\"schema\": \"{schema}\"")),
            "docs/USAGE.md line {line_no} (schema key): JSON schema is not {schema:?}"
        );
    }

    // ---- top-k effect ----------------------------------------------------

    /// `--top-k` is documented as gallery rows per axis — its effect is
    /// scoped to the gallery, not the JSON. Behaviorally: the gallery
    /// SVG count is min(top-k, scored per axis), the skipped count is
    /// refused rows (independent of top-k), and the JSON bytes are
    /// unchanged.
    #[test]
    fn usage_top_k_affects_gallery_not_json() {
        let doc = usage_doc();
        let (line_no, line) =
            anchor_line_for(&doc, "gallery rows per axis", "docs/USAGE.md: --top-k effect pin");
        assert!(
            line.contains("gallery"),
            "docs/USAGE.md line {line_no} (--top-k effect): row {line:?} should name the gallery"
        );
        let outcome = shared_outcome();
        let scored = outcome.delta_rows.iter().filter(|r| r.rank > 0).count();
        let refused = outcome.delta_rows.iter().filter(|r| r.rank == 0).count();
        let json = leaderboard_json(outcome);
        let tmp = std::env::temp_dir();
        let pid = std::process::id();
        let dir1 = tmp.join(format!("tess_explore_contract_topk1_{pid}"));
        let dir5 = tmp.join(format!("tess_explore_contract_topk5_{pid}"));
        let _ = std::fs::remove_dir_all(&dir1);
        let _ = std::fs::remove_dir_all(&dir5);
        let (w1, s1) = explore_write_gallery(outcome, dir1.to_str().unwrap(), 1)
            .expect("gallery at top-k 1 must succeed");
        let (w5, s5) = explore_write_gallery(outcome, dir5.to_str().unwrap(), 5)
            .expect("gallery at top-k 5 must succeed");
        assert_eq!(
            w1,
            scored.min(1),
            "docs/USAGE.md line {line_no} (--top-k effect): top-k 1 wrote {w1} SVGs, expected {}",
            scored.min(1)
        );
        assert_eq!(
            w5,
            scored.min(5),
            "docs/USAGE.md line {line_no} (--top-k effect): top-k 5 wrote {w5} SVGs, expected {}",
            scored.min(5)
        );
        assert_eq!(
            s1, refused,
            "docs/USAGE.md line {line_no} (--top-k effect): top-k 1 skipped {s1}, expected {refused} refused rows"
        );
        assert_eq!(
            s5, refused,
            "docs/USAGE.md line {line_no} (--top-k effect): top-k 5 skipped {s5}, expected {refused} refused rows"
        );
        assert!(
            w5 >= w1,
            "docs/USAGE.md line {line_no} (--top-k effect): more top-k must not write fewer SVGs ({w1} vs {w5})"
        );
        // The JSON builder has no top-k input — the JSON bytes are the same
        // across the two gallery writers.
        assert_eq!(
            json,
            leaderboard_json(outcome),
            "docs/USAGE.md line {line_no} (--top-k effect): JSON must not depend on top-k"
        );
        // Gallery file naming: <substrate>-d<delta>-r<rank>.svg
        let mut names: Vec<String> = std::fs::read_dir(&dir5)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        for n in &names {
            assert!(
                n.starts_with("square-d") && n.ends_with(".svg") && n.contains("-r"),
                "docs/USAGE.md line {line_no} (gallery naming): {n:?} must match <substrate>-d<delta>-r<rank>.svg"
            );
        }
        let _ = std::fs::remove_dir_all(&dir1);
        let _ = std::fs::remove_dir_all(&dir5);
    }

    /// The sort contract is documented as "score ascending, ties by
    /// angle, refused sink with rank 0"; the leaderboard's emitted sort
    /// block must spell the same contract.
    #[test]
    fn usage_sort_contract_wording_matches_leaderboard() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(
            &doc,
            "the sort contract",
            "docs/USAGE.md: sort contract pin",
        );
        assert!(
            line.contains("score ascending")
                && line.contains("ties by angle")
                && line.contains("refused sink with rank 0"),
            "docs/USAGE.md line {line_no} (sort contract): line {line:?} should state score ascending, ties by angle + refused sink with rank 0"
        );
        let outcome = shared_outcome();
        let json = leaderboard_json(outcome);
        assert!(
            json.contains("\"delta\": \"score asc, delta_deg asc (refused sink, rank 0)\""),
            "docs/USAGE.md line {line_no} (sort contract): JSON sort block must spell score asc, delta_deg asc (refused sink, rank 0), got: {json}"
        );
    }

    // ---- refusal / violation row contract -------------------------------

    /// Refusals and incomplete partitions are documented as named in
    /// `feasibility` (`refused: <reason>` / `incomplete_partition`) and
    /// closure violations as a `closure_violation` finding; the builder
    /// must spell exactly those.
    #[test]
    fn usage_refusal_and_violation_row_contract_matches_builder() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(
            &doc,
            "incomplete_partition",
            "docs/USAGE.md: refusal/violation row contract pin",
        );
        assert!(
            line.contains("refused:"),
            "docs/USAGE.md line {line_no}: line {line:?} should spell the refused refusal format"
        );
        assert!(
            line.contains("incomplete_partition"),
            "docs/USAGE.md line {line_no}: line {line:?} should spell incomplete_partition"
        );
        assert!(
            line.contains("closure_violation"),
            "docs/USAGE.md line {line_no}: line {line:?} should spell closure_violation"
        );

        // δ row with a generation refusal — feasibility spells the reason.
        let mut f = SweepFeatures::default();
        f.generation_message = Some("test-refused-reason");
        let refused_row = DeltaRow {
            substrate_id: "square".to_string(),
            delta_deg: 45.0,
            features: f,
            score: None,
            rank: 0,
        };
        let json = leaderboard_json(&SweepOutcome {
            substrate_id: "square".to_string(),
            delta_rows: vec![refused_row],
            theta_rows: vec![],
            delta_tiles: vec![],
        });
        assert!(
            json.contains("refused: test-refused-reason"),
            "docs/USAGE.md line {line_no} (refusal row contract): refused row must spell the reason, json={json}"
        );

        // δ row with a closure violation — recorded as a closure_violation finding.
        let mut f2 = SweepFeatures::default();
        f2.closure_violation = Some("test-violation".to_string());
        let violation_row = DeltaRow {
            substrate_id: "square".to_string(),
            delta_deg: 90.0,
            features: f2,
            score: Some(0.5),
            rank: 1,
        };
        let json = leaderboard_json(&SweepOutcome {
            substrate_id: "square".to_string(),
            delta_rows: vec![violation_row],
            theta_rows: vec![],
            delta_tiles: vec![],
        });
        assert!(
            json.contains("\"closure_violation\": \"test-violation\""),
            "docs/USAGE.md line {line_no} (violation row contract): violation row must be recorded, json={json}"
        );

        // θ row with an incomplete partition — feasibility spells incomplete_partition.
        let mut tf = ThetaFeatures::default();
        tf.partition_complete = false;
        let theta_row = ThetaRow {
            substrate_id: "hankin-4-8-8-motifs".to_string(),
            theta_offset_deg: 0.0,
            features: tf,
            score: None,
            rank: 0,
        };
        let json = leaderboard_json(&SweepOutcome {
            substrate_id: "hankin-4-8-8-motifs".to_string(),
            delta_rows: vec![],
            theta_rows: vec![theta_row],
            delta_tiles: vec![],
        });
        assert!(
            json.contains("incomplete_partition"),
            "docs/USAGE.md line {line_no} (partition contract): incomplete-partition row must be named, json={json}"
        );
    }
}

// ---------------------------------------------------------------------------
// USAGE.md export-section contract pins (audit IX doc-vs-code made permanent).
// ---------------------------------------------------------------------------
//
// Same discipline as tests_explore_contract: doc claims are extracted from
// docs/USAGE.md — zero-or-one match per anchor, failures naming the file +
// line + claim — and compared against the live parse layer, the SVG writer
// and the tile-budget constant. No CLI process spawn, no interactive TUI;
// purely test-only. Deliberately NOT pinned here:
//   - exact tile counts in the taylor-socolar examples (example-specific
//     narrative, not a contract claim)
//
// `--band-w` "requires `--decoration`" IS pinned
// (usage_band_w_requires_decoration_matches_doc): the doc claim and the
// enforcement are asserted together — parse_export errors with a named parse
// error when `--band-w` is given without `--decoration`.
// Doc-vs-code coupling pins + byte gates for docs/USAGE.md's `theta`
// section and the v2 leaderboard emission (modeled on the explore
// contract module): the theta flag set matches parse_theta, the
// emission is byte-deterministic across runs (document and CLI levels),
// and the emitted document is pinned to the banked artifact's bytes
// (FNV-1a-64 + length; the full sha256 equality is re-measured against
// the CLI output at landing in the job report). No CLI process spawn;
// purely test-only.
#[cfg(test)]
mod tests_theta_contract {
    use super::{parse_theta, theta, theta_v2_document};

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn usage_doc() -> String {
        // Baked into the binary at compile time (include_str!) — the doc
        // and the compiled pins share one commit; a docs/USAGE.md change
        // forces a recompile, closing the mid-suite doc/binary race
        // window.
        include_str!("../../../docs/USAGE.md").to_string()
    }

    /// FNV-1a 64 (offset basis 0xcbf29ce484222325, prime 0x100000001b3).
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    #[test]
    fn usage_theta_flag_set_matches_code() {
        let doc = usage_doc();
        // The theta table documents exactly the flag set parse_theta
        // accepts: the --out row (default stdout), matched by its unique
        // meaning-cell anchor.
        let anchor = "write the v2 leaderboard JSON to PATH instead of printing it";
        let positions: Vec<usize> = doc.match_indices(anchor).map(|(i, _)| i).collect();
        assert_eq!(
            positions.len(),
            1,
            "docs/USAGE.md: the theta --out row anchor must be unique"
        );
        let line_start = doc[..positions[0]].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let line_end = doc[positions[0]..]
            .find('\n')
            .map(|i| positions[0] + i)
            .unwrap_or(doc.len());
        let line = &doc[line_start..line_end];
        let cells: Vec<String> = line.split('|').map(|c| c.trim().to_string()).collect();
        assert!(
            cells.len() >= 4,
            "docs/USAGE.md: theta --out row must be flag|default|meaning: {line:?}"
        );
        let doc_flag = cells[1]
            .trim_start_matches('`')
            .trim_end_matches('`')
            .split(' ')
            .next()
            .unwrap();
        assert_eq!(
            doc_flag, "--out",
            "docs/USAGE.md: theta table row flag cell: {line:?}"
        );
        // The section exists, names the v2 schema exactly once, and
        // states the emission path this subcommand reuses.
        assert_eq!(
            doc.matches("`theta-search-leaderboard/v2`").count(),
            1,
            "docs/USAGE.md: the theta section must name the v2 schema exactly once"
        );
        assert!(
            doc.contains("**theta** —"),
            "docs/USAGE.md: the theta walkthrough paragraph must be present"
        );
        assert!(
            doc.contains("`run_search` → `run_refinement` → `leaderboard_json_v2_with`"),
            "docs/USAGE.md: the theta section must state the caller-computed emission path"
        );
        // Each documented flag parses (both spellings); unknown options
        // are named parse errors.
        for flag in ["--out", "-o"] {
            parse_theta(&args(&[flag, "x"]))
                .unwrap_or_else(|e| panic!("docs/USAGE.md: theta {flag} must parse ({e})"));
        }
        let err = parse_theta(&args(&["--bogus"])).unwrap_err();
        assert!(
            err.contains("unknown option --bogus"),
            "docs/USAGE.md: unknown theta option must be a named parse error, got {err:?}"
        );
    }

    #[test]
    fn theta_v2_document_is_two_run_byte_identical() {
        // B1 (document level): the whole-search v2 emission is a pure
        // function of the fixed probe — two full search + refinement +
        // emission passes produce the same bytes.
        // PERF (M312, test-only): the two independent full-search passes
        // run concurrently in scoped threads — each still builds its own
        // FRESH registry (the M304 cache never reaches theta_search's
        // internal `crate::registry()` calls), so the two-run byte-identity
        // contract is preserved exactly; only this gate's wall time drops.
        // The byte/count asserts stay on this thread, in the original order.
        let (a, n_a, b, n_b) = std::thread::scope(|s| {
            let ha = s.spawn(|| theta_v2_document());
            let hb = s.spawn(|| theta_v2_document());
            let (a, n_a) = ha.join().expect("theta run A thread");
            let (b, n_b) = hb.join().expect("theta run B thread");
            (a, n_a, b, n_b)
        });
        assert_eq!(a, b, "theta v2 document two-run byte identity");
        assert_eq!(n_a, n_b, "refined row count is deterministic");
        assert!(
            a.starts_with("{\"schema\": \"theta-search-leaderboard/v2\""),
            "the document must lead with the v2 schema"
        );
    }

    #[test]
    fn theta_cli_two_runs_produce_identical_bytes() {
        // B1 (CLI level): two `theta --out` runs write identical files
        // (mirrors explore_two_runs_produce_identical_bytes).
        let tmp = std::env::temp_dir();
        let name = std::process::id().to_string();
        let out_a = tmp.join(format!("tess_theta_a_{name}.json"));
        let out_b = tmp.join(format!("tess_theta_b_{name}.json"));
        // PERF (M312, test-only): the two independent `theta --out` runs
        // execute concurrently in scoped threads — each writes its own
        // file and builds its own FRESH registry, so the CLI two-run
        // byte-identity contract is preserved exactly.
        let argv_a = args(&["--out", &out_a.to_string_lossy()]);
        let argv_b = args(&["--out", &out_b.to_string_lossy()]);
        std::thread::scope(|s| {
            let ha = s.spawn(move || theta(&argv_a).expect("theta run A succeeds"));
            let hb = s.spawn(move || theta(&argv_b).expect("theta run B succeeds"));
            ha.join().expect("theta run A thread");
            hb.join().expect("theta run B thread");
        });
        assert_eq!(
            std::fs::read(&out_a).unwrap(),
            std::fs::read(&out_b).unwrap(),
            "theta CLI two-run byte identity"
        );
        let _ = std::fs::remove_file(&out_a);
        let _ = std::fs::remove_file(&out_b);
    }

    #[test]
    fn theta_v2_document_matches_the_banked_bytes() {
        // B2 (in-suite surrogate): the emitted document is pinned to the
        // banked artifact's bytes — .scratch/theta-search-ext/v2_final.json
        // (137,591 B, sha256 dedebfc60452b6c1d1d617c0622507f9891c7375c22c
        // 07b17f235b327b274217, FNV-1a-64 0x1a807fe9b7013ece, 18 refined
        // rows), produced by the landed caller-computed path this
        // subcommand reuses, so the CLI route (theta → theta_v2_document)
        // emits exactly these bytes by construction; the full-sha256 CLI
        // equality is re-measured at landing in the job report.
        let (json, refined_n) = theta_v2_document();
        assert_eq!(refined_n, 18, "refined row count");
        assert_eq!(json.len(), 137_591, "banked byte length");
        assert_eq!(
            fnv1a64(json.as_bytes()),
            0x1a807fe9b7013ece,
            "banked FNV-1a-64"
        );
        assert!(
            json.starts_with("{\"schema\": \"theta-search-leaderboard/v2\", \"region\":"),
            "schema + region must lead the document"
        );
    }
}

#[cfg(test)]
mod tests_export_contract {
    use super::{export, parse_export};
    use tess_core::strapwork::Decoration;
    use tess_core::view::ColorMode;
    use tess_tilings::lattice::MAX_TILES;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn usage_doc() -> String {
        // Baked into the binary at compile time (include_str!) — the doc and the
        // compiled pins share one commit; a docs/USAGE.md change forces a
        // recompile, closing the mid-suite doc/binary race window.
        include_str!("../../../docs/USAGE.md").to_string()
    }

    /// The unique byte position of `anchor`; else panic loudly.
    fn unique_anchor(text: &str, anchor: &str, what: &str) -> usize {
        let positions: Vec<usize> = text.match_indices(anchor).map(|(i, _)| i).collect();
        match positions.len() {
            0 => panic!("{what}: anchor missing: {anchor:?}"),
            1 => positions[0],
            n => panic!("{what}: anchor ambiguous ({n} matches): {anchor:?}"),
        }
    }

    /// 1-based line number of the anchor at `pos`.
    fn anchor_line(text: &str, pos: usize) -> usize {
        text[..pos].chars().filter(|&c| c == '\n').count() + 1
    }

    /// Whitespace-normalized single line containing `pos`.
    fn line_region(text: &str, pos: usize) -> String {
        let start = text[..pos].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let end = text[pos..].find('\n').map(|i| pos + i).unwrap_or(text.len());
        text[start..end]
            .chars()
            .map(|c| if c.is_whitespace() { ' ' } else { c })
            .collect()
    }

    /// The parsed digit run immediately following `marker` on `line`.
    fn digits_after(line: &str, marker: &str, what: &str) -> usize {
        let i = line
            .find(marker)
            .unwrap_or_else(|| panic!("{what}: marker {marker:?} missing on the anchor's line"));
        let after = &line[i + marker.len()..];
        let mut digits = String::new();
        for c in after.chars() {
            if c.is_ascii_digit() {
                digits.push(c);
            } else if !digits.is_empty() {
                break;
            }
        }
        digits.parse().unwrap_or_else(|_| panic!("{what}: no digit after {marker:?}"))
    }

    /// The (line number, whitespace-normalized line) of a unique anchor,
    /// with a failure message naming the file + line + claim.
    fn anchor_line_for(text: &str, anchor: &str, claim: &str) -> (usize, String) {
        let pos = unique_anchor(text, anchor, &format!("docs/USAGE.md: {claim}"));
        (anchor_line(text, pos), line_region(text, pos))
    }

    /// Split a table line into trimmed cells; cells[1] = flag, cells[2] =
    /// default, cells[3] = meaning (cells[0] is the empty leading cell).
    fn table_cells(line: &str, what: &str) -> Vec<String> {
        let cells: Vec<String> = line.split('|').map(|c| c.trim().to_string()).collect();
        assert!(
            cells.len() >= 4,
            "{what}: expected flag|default|meaning in {line:?}"
        );
        cells
    }

    /// Resolve a table-row anchor and return (line_no, line, cells).
    fn export_table_row(
        text: &str,
        anchor: &str,
        claim: &str,
    ) -> (usize, String, Vec<String>) {
        let (line_no, line) = anchor_line_for(text, anchor, claim);
        let cells = table_cells(&line, &format!("docs/USAGE.md line {line_no} ({claim})"));
        (line_no, line, cells)
    }

    /// Extract flag names from a flag cell: "`--width` / `--height`" →
    /// ["--width", "--height"]; "`--out`, `-o`" → ["--out", "-o"].
    fn flag_names(cell: &str) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for part in cell.split(['/', ',']) {
            let part = part.trim().trim_start_matches('`').trim_end_matches('`').trim();
            if part.is_empty() {
                continue;
            }
            let word = part.split_whitespace().next().unwrap();
            if word.starts_with("--") || word == "-o" {
                out.push(word);
            }
        }
        out
    }

    /// A unique temp SVG path (per test tag), removed on success by the caller.
    fn temp_svg(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("tess_tui_export_contract_{tag}_{}.svg", std::process::id()))
    }

    /// The background rect attributes from a rendered SVG (world units).
    fn background_rect(svg: &str) -> (f64, f64, f64, f64) {
        let i = svg.find("<rect ").unwrap_or_else(|| panic!("SVG has no <rect>: {svg}"));
        let rest = &svg[i..];
        let end = rest.find("/>").unwrap_or(rest.len());
        let tag = &rest[..end];
        let get = |key: &str| -> f64 {
            let needle = format!("{key}=\"");
            let j = tag.find(&needle).unwrap_or_else(|| {
                panic!("rect attribute {key}=\" missing in {tag}")
            });
            let after = &tag[j + needle.len()..];
            let e = after.find('"').expect("rect attribute truncated");
            after[..e].parse().unwrap_or_else(|_| panic!("rect attribute {key} not numeric: {tag}"))
        };
        (get("x"), get("y"), get("width"), get("height"))
    }

    /// Every numeric-looking token in the SVG parses as a finite f64,
    /// and no NaN/inf literal appears anywhere in the document.
    fn all_tokens_finite(svg: &str) -> bool {
        if svg.contains("NaN") || svg.contains("inf") {
            return false;
        }
        let mut tok = String::new();
        let check = |t: &str| -> bool {
            if t.chars().any(|c| c.is_ascii_digit()) {
                match t.parse::<f64>() {
                    Ok(f) => f.is_finite(),
                    Err(_) => false,
                }
            } else {
                true
            }
        };
        for c in svg.chars() {
            if c.is_ascii_digit() || c == '.' || c == '-' || c == '+' || c == 'e' || c == 'E' {
                tok.push(c);
            } else {
                if !tok.is_empty() && !check(&tok) {
                    return false;
                }
                tok.clear();
            }
        }
        if !tok.is_empty() && !check(&tok) {
            return false;
        }
        true
    }

    // ---- flag set -------------------------------------------------------

    /// The export table documents exactly the flags the parse layer accepts;
    /// every documented flag parses; an unknown option errors.
    #[test]
    fn usage_export_flag_set_matches_code() {
        let doc = usage_doc();
        let rows = [
            ("tiling id, see `list` |", "--tiling"),
            ("absolute-geometry card render route", "--abs"),
            ("SVG canvas size in px", "--width"),
            ("uniform scale", "--scale"),
            ("rotation in degrees", "--rotation"),
            ("center the view at world", "--center"),
            ("override a tiling parameter", "--param"),
            ("| `--mode` | pattern |", "--mode"),
            ("Hankin PIC strapwork walls", "--strapwork"),
            ("Islamic parquet deformation", "--deform"),
            ("ornamentation style", "--decoration"),
            ("band width in world units", "--band-w"),
            ("medallion third layer", "--medallion-weave"),
            ("monster medallion figure", "--motif"),
            ("declared interstitial secondary layer", "--interstitial-weave"),
            ("construction-line render (islamic expansion, phase 2)", "--construction-lines"),
            ("orientation-class set of the", "--construction-classes"),
            ("supertile-member tiles", "--highlight-supertiles"),
            ("enantiomorph", "--mirror"),
            ("centroid dual", "--dual-overlay"),
            ("certified wallpaper-group symmetry elements", "--symmetry-overlay"),
            ("two vertex-figure-class orbits", "--vertex-orbits"),
            ("lightened accent of their own mode color", "--highlight-reflected"),
            ("large tile of an aperiodic family", "--large-tile-outline"),
            ("copy across that edge", "--tile-marks"),
            ("prototile-inset overlay for the 14 shaped", "--prototile-insets"),
            ("strap-line render style", "--strap-lines"),
            ("restrained islamic 3-tone palette", "--strapwork-bands"),
            ("role→color taxonomy", "--palette"),
            ("θ_e contact-angle freedom on the two-point carriers", "--two-point-theta"),
            ("split-δ freedom as a fraction of the carrier's class-0 edge", "--two-point-delta"),
            ("per-class motif-angle offsets in degrees, comma-separated", "--motif-offset"),
            ("output SVG file", "--out"),
        ];
        let mut documented: Vec<String> = Vec::new();
        for (anchor, _flag) in rows {
            let (line_no, _line, cells) =
                export_table_row(&doc, anchor, "docs/USAGE.md: export flag-set pin");
            let found = flag_names(&cells[1]);
            assert!(
                !found.is_empty(),
                "docs/USAGE.md line {line_no} (flag set): no flag name in cells[1] {:?}",
                cells[1]
            );
            documented.extend(found.into_iter().map(|s| s.to_string()));
        }
        let expected: &[&str] = &[
            "--tiling", "--width", "--height", "--scale", "--rotation", "--center",
            "--param", "--mode", "--strapwork", "--deform", "--decoration",
            "--band-w", "--medallion-weave", "--motif", "--highlight-supertiles", "--mirror",
            "--dual-overlay", "--symmetry-overlay", "--vertex-orbits",
            "--highlight-reflected", "--large-tile-outline", "--tile-marks",
            "--prototile-insets", "--strapwork-bands", "--palette", "--interstitial-weave",
            "--construction-lines", "--construction-classes",
            "--two-point-theta", "--two-point-delta", "--motif-offset",
            "--strap-lines", "--abs", "--out", "-o",
        ];
        for flag in expected {
            assert!(
                documented.iter().any(|f| f == flag),
                "docs/USAGE.md: flag {flag:?} missing from the documented set {documented:?}"
            );
        }
        assert_eq!(
            documented.len(),
            expected.len(),
            "docs/USAGE.md: documented flags must match exactly (documented {documented:?} vs expected {expected:?})"
        );

        // Unknown options are named parse errors.
        for other in ["--bogus", "--bogus-two"] {
            let err = parse_export(&args(&["--tiling", "square", other])).unwrap_err();
            assert!(
                err.contains("unknown option"),
                "docs/USAGE.md: unknown option must be a named parse error, got {err:?}"
            );
        }

        // Every documented flag parses successfully (values chosen valid).
        let cases: Vec<(&[&str], &str)> = vec![
            (&["--tiling", "square", "--width", "400", "--height", "300"], "--width/--height"),
            (&["--tiling", "square", "--scale", "2.0"], "--scale"),
            (&["--tiling", "square", "--rotation", "45"], "--rotation"),
            (&["--tiling", "square", "--center", "1,2"], "--center"),
            (&["--tiling", "square", "--param", "scale=2.0"], "--param"),
            (&["--tiling", "square", "--mode", "pattern"], "--mode"),
            (&["--tiling", "square", "--strapwork", "45"], "--strapwork"),
            (&["--tiling", "square", "--deform", "sine", "60", "15", "1"], "--deform"),
            (&["--tiling", "square", "--strapwork", "45", "--decoration", "fill"], "--decoration"),
            (&["--tiling", "square", "--band-w", "0.2", "--strapwork", "45", "--decoration", "fill"], "--band-w"),
            (&["--tiling", "square", "--strapwork", "45", "--medallion-weave"], "--medallion-weave"),
            (&["--tiling", "penrose", "--strapwork", "36", "--motif", "22e"], "--motif"),
            (&["--tiling", "penrose", "--strapwork", "36", "--motif", "aa"], "--motif aa"),
            (
                &[
                    "--tiling",
                    "dodecagon-hexagram-honeycomb",
                    "--strapwork",
                    "60",
                    "--medallion-weave",
                    "--interstitial-weave",
                    "star:45",
                ],
                "--interstitial-weave",
            ),
            (
                &[
                    "--tiling",
                    "dodecagon-hexagram-honeycomb",
                    "--strapwork",
                    "60",
                    "--construction-lines",
                ],
                "--construction-lines",
            ),
            (
                &[
                    "--tiling",
                    "dodecagon-hexagram-honeycomb",
                    "--strapwork",
                    "60",
                    "--construction-lines",
                    "--construction-classes",
                    "0,60,120",
                ],
                "--construction-classes",
            ),
            (&["--tiling", "square", "--highlight-supertiles"], "--highlight-supertiles"),
            (&["--tiling", "square", "--mirror"], "--mirror"),
            (&["--tiling", "square", "--dual-overlay"], "--dual-overlay"),
            (&["--tiling", "square", "--symmetry-overlay"], "--symmetry-overlay"),
            (&["--tiling", "square", "--vertex-orbits"], "--vertex-orbits"),
            (&["--tiling", "hat", "--highlight-reflected"], "--highlight-reflected"),
            (&["--tiling", "hat", "--large-tile-outline"], "--large-tile-outline"),
            (&["--tiling", "ih1-p1-hexagon", "--tile-marks"], "--tile-marks"),
            (&["--tiling", "hat", "--prototile-insets"], "--prototile-insets"),
            (&["--tiling", "square", "--strap-lines"], "--strap-lines"),
            (
                &[
                    "--tiling",
                    "girih-star-cross",
                    "--strapwork",
                    "60",
                    "--strapwork-bands",
                ],
                "--strapwork-bands",
            ),
            (
                &[
                    "--tiling",
                    "girih-star-cross",
                    "--strapwork",
                    "60",
                    "--strapwork-bands",
                    "--palette",
                    "invert",
                ],
                "--palette",
            ),
            (
                &["--tiling", "hankin-square-two-point", "--two-point-theta", "38", "--two-point-delta", "0.25"],
                "--two-point-theta/--two-point-delta",
            ),
            (&["--tiling", "hankin-4-8-8-motifs", "--motif-offset", "5,-5"], "--motif-offset"),
            (&["--tiling", "square", "--out", "a.svg"], "--out"),
            (&["--tiling", "square", "-o", "b.svg"], "-o"),
            (&["--abs", "sphere-33"], "--abs"),
        ];
        for (argv, what) in cases {
            parse_export(&args(argv))
                .unwrap_or_else(|e| panic!("docs/USAGE.md: documented flag {what} must parse: {e}"));
        }

        // The --abs row's carry contract: only --out rides; every other
        // flag (including --tiling) is a named parse refusal, and an
        // empty card id is named at parse time. Values are valid so the
        // refusal under test is the carry audit, not a value parse error.
        for (extra, flag) in [
            (["--tiling", "square"], "--tiling"),
            (["--strapwork", "45"], "--strapwork"),
            (["--palette", "invert"], "--palette"),
        ] {
            let mut argv: Vec<&str> = vec!["--abs", "sphere-33"];
            argv.extend_from_slice(&extra);
            let err = parse_export(&args(&argv)).unwrap_err();
            assert!(
                err.contains("--abs renders carry only --out"),
                "docs/USAGE.md: {flag} with --abs must be a named refusal, got {err:?}"
            );
        }
        let err = parse_export(&args(&["--abs", "sphere-33", "-o", "a.svg"])).unwrap();
        assert_eq!(err.abs_card.as_deref(), Some("sphere-33"));
        let err = parse_export(&args(&["--abs", ""])).unwrap_err();
        assert!(
            err.contains("--abs requires a card id"),
            "docs/USAGE.md: empty --abs id must be a named parse error, got {err:?}"
        );

        // --band-w WITHOUT --decoration is a named parse error (the doc's
        // "requires `--decoration`" requirement); it is not silently accepted.
        let err = parse_export(&args(&["--tiling", "square", "--band-w", "0.2"])).unwrap_err();
        assert!(
            err.contains("--band-w requires --decoration"),
            "docs/USAGE.md: --band-w without --decoration must be a named parse error, got {err:?}"
        );

        // --highlight-supertiles, --mirror, --dual-overlay and
        // --symmetry-overlay are documented as mutually exclusive with
        // --decoration (the decoration replaces the tiling render); each
        // must be a named parse error, not a silent no-op.
        for flag in [
            "--highlight-supertiles",
            "--mirror",
            "--dual-overlay",
            "--symmetry-overlay",
            "--vertex-orbits",
            "--highlight-reflected",
            "--large-tile-outline",
            "--tile-marks",
            "--strap-lines",
            "--strapwork-bands",
        ] {
            let err = parse_export(&args(&[
                "--tiling", "square", "--strapwork", "45", "--decoration", "fill", flag,
            ]))
            .unwrap_err();
            assert!(
                err.contains(flag),
                "docs/USAGE.md: {flag} with --decoration must be a named parse error, got {err:?}"
            );
            assert!(
                err.contains("--decoration"),
                "docs/USAGE.md: {flag} with --decoration must name the collision, got {err:?}"
            );
        }
    }

    // ---- requirement claim: --band-w requires --decoration ---------------

    /// The doc states that `--band-w` "requires `--decoration`"; parse_export
    /// enforces it as a named parse error (not silently accepted). Failures
    /// name the file + line + claim.
    #[test]
    fn usage_band_w_requires_decoration_matches_doc() {
        let doc = usage_doc();
        let claim = "docs/USAGE.md: --band-w requires --decoration pin";

        // Doc side: the "(requires `--decoration`)" claim lives on the band-w row.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "band width in world units",
            claim,
        );
        assert!(
            cells[1].contains("--band-w"),
            "docs/USAGE.md line {line_no} (--band-w row): flag cell {:?} should name --band-w",
            cells[1]
        );
        assert!(
            cells[3].contains("requires `--decoration`"),
            "docs/USAGE.md line {line_no} (--band-w requires --decoration): meaning cell {:?} must claim \"requires `--decoration`\"",
            cells[3]
        );

        // Code side: the claim is enforced — --band-w without --decoration is a
        // named parse error, and the valid combination still parses.
        let err = parse_export(&args(&["--tiling", "square", "--band-w", "0.2"])).unwrap_err();
        assert!(
            err.contains("--band-w requires --decoration"),
            "docs/USAGE.md line {line_no} (--band-w requires --decoration): named parse error expected, got {err:?}"
        );
        parse_export(&args(&["--tiling", "square", "--band-w", "0.2", "--strapwork", "45", "--decoration", "fill"]))
            .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--band-w requires --decoration): --band-w WITH --decoration must parse: {e}"));
        parse_export(&args(&["--tiling", "square", "--band-w", "0.2", "--deform", "sine", "60", "15", "1", "--decoration", "fill"]))
            .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--band-w requires --decoration): --band-w WITH --decoration (deform) must parse: {e}"));
    }

    // ---- requirement claims: --motif gate row ----------------------------

    /// The doc states that `--motif` "requires `--strapwork DEG`" and is
    /// "mutually exclusive with `--medallion-weave`" (refused with
    /// `--deform` and `--dual-overlay`); parse_export enforces every
    /// claim as a named parse error, unknown motif values are refused by
    /// name, and the valid combination parses.
    #[test]
    fn usage_motif_gates_match_doc() {
        let doc = usage_doc();
        let claim = "docs/USAGE.md: --motif gate pin";

        // Doc side: the claims live on the --motif row.
        let (line_no, _line, cells) =
            export_table_row(&doc, "monster medallion figure", claim);
        assert!(
            cells[1].contains("--motif"),
            "docs/USAGE.md line {line_no} (--motif row): flag cell {:?} should name --motif",
            cells[1]
        );
        assert!(
            cells[3].contains("requires `--strapwork DEG`"),
            "docs/USAGE.md line {line_no} (--motif requires --strapwork): meaning cell {:?} must claim \"requires `--strapwork DEG`\"",
            cells[3]
        );
        assert!(
            cells[3].contains("mutually exclusive with `--medallion-weave`"),
            "docs/USAGE.md line {line_no} (--motif exclusions): meaning cell {:?} must claim the --medallion-weave exclusion",
            cells[3]
        );

        // Code side: every claim is enforced as a named parse error.
        let err = parse_export(&args(&["--tiling", "penrose", "--motif", "22e"])).unwrap_err();
        assert!(
            err.contains("--motif requires --strapwork DEG"),
            "docs/USAGE.md line {line_no} (--motif requires --strapwork): named parse error expected, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "penrose", "--strapwork", "36", "--motif", "22e", "--medallion-weave",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--motif") && err.contains("--medallion-weave"),
            "docs/USAGE.md line {line_no} (--motif exclusions): the collision must name both flags, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "penrose", "--deform", "sine", "36", "10", "1", "--motif", "22e",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--motif") && err.contains("--strapwork"),
            "docs/USAGE.md line {line_no} (--motif refused with --deform): named parse error expected, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "penrose", "--strapwork", "36", "--motif", "22e", "--dual-overlay",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--motif") && err.contains("--dual-overlay"),
            "docs/USAGE.md line {line_no} (--motif refused with --dual-overlay): named parse error expected, got {err:?}"
        );

        // Unknown motif values are refused by name at parse time
        // (mirroring the --decoration value refusal).
        let err = parse_export(&args(&[
            "--tiling", "penrose", "--strapwork", "36", "--motif", "24x",
        ]))
        .unwrap_err();
        assert!(
            err.contains("bad --motif '24x'") && err.contains("expected 22e | aa"),
            "docs/USAGE.md line {line_no} (--motif values): unknown motif must name the value and the expected set, got {err:?}"
        );

        // The valid combinations still parse (both values).
        for v in ["22e", "aa"] {
            parse_export(&args(&[
                "--tiling", "penrose", "--strapwork", "36", "--motif", v,
            ]))
            .unwrap_or_else(|e| {
                panic!("docs/USAGE.md line {line_no} (--motif gate pin): valid --motif {v} must parse: {e}")
            });
        }
    }

    // ---- requirement claims: --interstitial-weave gate row ----------------

    /// The doc states that `--interstitial-weave` "requires
    /// `--medallion-weave` and `--strapwork DEG`", is "mutually exclusive
    /// with `--motif`" and "refused with `--deform` and `--dual-overlay`",
    /// and that non-carrier tilings and the `plain:<deg> == --strapwork`
    /// no-op trap are named refusals; parse_export enforces every claim as
    /// a named parse error, unknown values are refused by name, and the
    /// valid combinations parse.
    #[test]
    fn usage_interstitial_weave_gates_match_doc() {
        let doc = usage_doc();
        let claim = "docs/USAGE.md: --interstitial-weave gate pin";

        // Doc side: the claims live on the --interstitial-weave row.
        let (line_no, _line, cells) =
            export_table_row(&doc, "declared interstitial secondary layer", claim);
        assert!(
            cells[1].contains("--interstitial-weave"),
            "docs/USAGE.md line {line_no} (--interstitial-weave row): flag cell {:?} should name --interstitial-weave",
            cells[1]
        );
        assert!(
            cells[3].contains("requires `--medallion-weave`"),
            "docs/USAGE.md line {line_no} (--interstitial-weave requires --medallion-weave): meaning cell {:?} must claim \"requires `--medallion-weave`\"",
            cells[3]
        );
        assert!(
            cells[3].contains("`--strapwork DEG`"),
            "docs/USAGE.md line {line_no} (--interstitial-weave requires --strapwork): meaning cell {:?} must claim the --strapwork DEG requirement",
            cells[3]
        );
        assert!(
            cells[3].contains("mutually exclusive with `--motif`"),
            "docs/USAGE.md line {line_no} (--interstitial-weave exclusions): meaning cell {:?} must claim the --motif exclusion",
            cells[3]
        );
        assert!(
            cells[3].contains("refused with `--deform`"),
            "docs/USAGE.md line {line_no} (--interstitial-weave refusals): meaning cell {:?} must claim the --deform refusal",
            cells[3]
        );
        assert!(
            cells[3].contains("named refusal"),
            "docs/USAGE.md line {line_no} (--interstitial-weave non-carrier): meaning cell {:?} must claim the named refusal",
            cells[3]
        );

        // Code side: every claim is enforced as a named parse error.
        // Requires --medallion-weave (the secondary rides on the fused
        // medallion layer).
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--interstitial-weave", "star:45",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--interstitial-weave requires --medallion-weave"),
            "docs/USAGE.md line {line_no} (--interstitial-weave requires --medallion-weave): named parse error expected, got {err:?}"
        );
        // Requires --strapwork DEG (named on this flag when
        // --medallion-weave is itself absent; when --medallion-weave IS
        // set, its own pre-existing strapwork requirement names it
        // first — both are pinned below).
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb",
            "--interstitial-weave", "star:45",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--interstitial-weave requires --strapwork DEG"),
            "docs/USAGE.md line {line_no} (--interstitial-weave requires --strapwork): named parse error expected, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--medallion-weave",
            "--interstitial-weave", "star:45",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--medallion-weave requires --strapwork DEG"),
            "docs/USAGE.md line {line_no} (--medallion-weave set, no --strapwork): the medallion-weave strapwork requirement must fire, got {err:?}"
        );
        // Refused with --deform (the secondary fuses at a constant
        // contact angle) — named on this flag when --medallion-weave is
        // absent; when it is set, the pre-existing --medallion-weave
        // deform refusal fires first (pinned below).
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--deform", "sine", "60", "15", "1",
            "--interstitial-weave", "star:45",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--interstitial-weave") && err.contains("--strapwork"),
            "docs/USAGE.md line {line_no} (--interstitial-weave refused with --deform): named parse error expected, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--deform", "sine", "60", "15", "1",
            "--medallion-weave", "--interstitial-weave", "star:45",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--medallion-weave") && err.contains("--strapwork"),
            "docs/USAGE.md line {line_no} (--medallion-weave set with --deform): the medallion-weave deform refusal must fire, got {err:?}"
        );
        // Mutually exclusive with --motif (both select the medallion
        // third layer).
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--interstitial-weave", "star:45", "--motif", "22e",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--interstitial-weave") && err.contains("--motif"),
            "docs/USAGE.md line {line_no} (--interstitial-weave exclusions): the collision must name both flags, got {err:?}"
        );
        // Refused with --dual-overlay.
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--interstitial-weave", "star:45", "--dual-overlay",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--interstitial-weave") && err.contains("--dual-overlay"),
            "docs/USAGE.md line {line_no} (--interstitial-weave refused with --dual-overlay): named parse error expected, got {err:?}"
        );
        // The no-op trap: a `plain` secondary at the strapwork angle
        // re-derives the implicit interstice layer byte-for-byte — a
        // named refusal, not a silent identical file.
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--medallion-weave", "--interstitial-weave", "plain:60",
        ]))
        .unwrap_err();
        assert!(
            err.contains("no-op"),
            "docs/USAGE.md line {line_no} (--interstitial-weave no-op trap): the deg==delta coincidence must be refused by name, got {err:?}"
        );

        // Unknown values are refused by name at parse time (mirroring
        // the --motif value refusal).
        for (value, needle) in [
            ("plain60", "bad --interstitial-weave 'plain60'"),
            ("blob:45", "unknown kind 'blob'"),
            ("plain:xx", "bad --interstitial-weave angle: xx"),
            ("plain:nan", "--interstitial-weave angle must be a finite number: nan"),
            ("plain:-5", "--interstitial-weave angle must be >= 0: -5"),
        ] {
            let err = parse_export(&args(&[
                "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                "--medallion-weave", "--interstitial-weave", value,
            ]))
            .unwrap_err();
            assert!(
                err.contains(needle),
                "docs/USAGE.md line {line_no} (--interstitial-weave values): '{value}' must be refused by name, got {err:?}"
            );
        }
        // A missing value is a named parse error.
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--interstitial-weave",
        ]))
        .unwrap_err();
        assert!(
            err.contains("missing value for --interstitial-weave"),
            "docs/USAGE.md line {line_no} (--interstitial-weave value): a missing value must be a named parse error, got {err:?}"
        );

        // The valid combinations still parse and record the chosen
        // figure (chosen, never inferred).
        let a = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--medallion-weave", "--interstitial-weave", "star:45",
        ]))
        .unwrap_or_else(|e| {
            panic!("docs/USAGE.md line {line_no} (--interstitial-weave gate pin): valid star figure must parse: {e}")
        });
        assert_eq!(
            a.interstitial_weave,
            Some(tess_tilings::medallion::weave::InterstitialSel::Star { deg: 45.0 })
        );
        let a = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--medallion-weave", "--interstitial-weave", "plain:30",
        ]))
        .unwrap_or_else(|e| {
            panic!("docs/USAGE.md line {line_no} (--interstitial-weave gate pin): a non-degenerate plain figure must parse: {e}")
        });
        assert_eq!(
            a.interstitial_weave,
            Some(tess_tilings::medallion::weave::InterstitialSel::Plain { deg: 30.0 })
        );
    }

    // ---- requirement claims: --construction-lines gate rows ------------

    /// The doc states that `--construction-lines` "requires `--strapwork
    /// DEG`", that the map is δ-free (the DEG angle is the family gate
    /// only and does not change the construction geometry), names the
    /// forbidden consecutive triples and the single carrier, and that
    /// the flag is mutually exclusive with `--medallion-weave`,
    /// `--motif` and `--interstitial-weave` and refused with `--deform`
    /// and `--dual-overlay`; `--construction-classes` requires
    /// `--construction-lines`. parse_export enforces every claim as a
    /// named parse error; the render-time carrier refusal is tested at
    /// the export level. Failures name the file + line + claim.
    #[test]
    fn usage_construction_gates_match_doc() {
        let doc = usage_doc();
        let claim = "docs/USAGE.md: --construction-lines gate pin";

        // Doc side: the claims live on the --construction-lines row.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "construction-line render (islamic expansion, phase 2)",
            claim,
        );
        assert!(
            cells[1].contains("--construction-lines"),
            "docs/USAGE.md line {line_no} (--construction-lines row): flag cell {:?} should name --construction-lines",
            cells[1]
        );
        assert!(
            cells[3].contains("requires `--strapwork DEG`"),
            "docs/USAGE.md line {line_no} (--construction-lines requires --strapwork): meaning cell {:?} must claim \"requires `--strapwork DEG`\"",
            cells[3]
        );
        assert!(
            cells[3].contains("δ-free") && cells[3].contains("does not change the construction geometry"),
            "docs/USAGE.md line {line_no} (--construction-lines δ-free): meaning cell {:?} must document that DEG does not change the construction geometry (never a hidden no-op)",
            cells[3]
        );
        assert!(
            cells[3].contains("forbidden consecutive"),
            "docs/USAGE.md line {line_no} (--construction-lines forbidden triples): meaning cell {:?} must name the forbidden consecutive triples",
            cells[3]
        );
        assert!(
            cells[3].contains("Carrier: `dodecagon-hexagram-honeycomb`"),
            "docs/USAGE.md line {line_no} (--construction-lines carrier): meaning cell {:?} must name the single carrier",
            cells[3]
        );
        assert!(
            cells[3].contains("all-empty class set"),
            "docs/USAGE.md line {line_no} (--construction-lines all-empty refusal): meaning cell {:?} must name the all-empty class-set refusal",
            cells[3]
        );
        assert!(
            cells[3].contains("mutually exclusive with `--medallion-weave`"),
            "docs/USAGE.md line {line_no} (--construction-lines exclusions): meaning cell {:?} must claim the --medallion-weave exclusion",
            cells[3]
        );
        assert!(
            cells[3].contains("refused with `--deform`"),
            "docs/USAGE.md line {line_no} (--construction-lines refusals): meaning cell {:?} must claim the --deform refusal",
            cells[3]
        );

        // Doc side: the --construction-classes row.
        let (line_no, _line, cells) =
            export_table_row(&doc, "orientation-class set of the", claim);
        assert!(
            cells[1].contains("--construction-classes"),
            "docs/USAGE.md line {line_no} (--construction-classes row): flag cell {:?} should name --construction-classes",
            cells[1]
        );
        assert!(
            cells[3].contains("multiple of 15 in [0, 180)"),
            "docs/USAGE.md line {line_no} (--construction-classes grid): meaning cell {:?} must claim the 15° grid",
            cells[3]
        );
        assert!(
            cells[3].contains("requires `--construction-lines`"),
            "docs/USAGE.md line {line_no} (--construction-classes carrier): meaning cell {:?} must claim \"requires `--construction-lines`\"",
            cells[3]
        );

        // Code side: every claim is enforced as a named parse error.
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--construction-lines",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--construction-lines requires --strapwork DEG"),
            "docs/USAGE.md line {line_no} (--construction-lines requires --strapwork): named parse error expected, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--deform", "sine", "36", "10", "1",
            "--construction-lines",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--construction-lines") && err.contains("--deform"),
            "docs/USAGE.md line {line_no} (--construction-lines refused with --deform): named parse error expected, got {err:?}"
        );
        for (flag, argv) in [
            (
                "--medallion-weave",
                vec![
                    "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                    "--construction-lines", "--medallion-weave",
                ],
            ),
            (
                "--motif",
                vec![
                    "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                    "--construction-lines", "--motif", "22e",
                ],
            ),
            (
                "--interstitial-weave",
                vec![
                    "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                    "--construction-lines", "--interstitial-weave", "star:45",
                ],
            ),
            (
                "--dual-overlay",
                vec![
                    "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                    "--construction-lines", "--dual-overlay",
                ],
            ),
        ] {
            let err = parse_export(&args(&argv)).unwrap_err();
            assert!(
                err.contains("--construction-lines") && err.contains(flag),
                "docs/USAGE.md line {line_no} (--construction-lines exclusions): the collision with {flag} must name both flags, got {err:?}"
            );
        }
        // The class set without its carrier flag is a named refusal.
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--construction-classes", "0,60,120",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--construction-classes requires --construction-lines"),
            "docs/USAGE.md line {line_no} (--construction-classes requires --construction-lines): named parse error expected, got {err:?}"
        );
        // Off-grid degrees, duplicates and forbidden triples are named
        // parse refusals (the doc's grid + triple claims).
        for value in ["47.5", "60,60", "165,0,15"] {
            let err = parse_export(&args(&[
                "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                "--construction-lines", "--construction-classes", value,
            ]))
            .unwrap_err();
            assert!(
                err.contains(&format!("bad --construction-classes '{value}'")),
                "docs/USAGE.md line {line_no} (--construction-classes validation): {value} must be a named parse refusal, got {err:?}"
            );
        }

        // The valid combinations still parse and record the parsed
        // class set (default = the axis grid; explicit values replace it).
        let a = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--construction-lines",
        ]))
        .unwrap_or_else(|e| {
            panic!("docs/USAGE.md line {line_no} (--construction-lines gate pin): the flag alone must parse: {e}")
        });
        assert!(a.construction_lines);
        assert_eq!(a.construction_classes, vec![0, 4, 8], "default is the axis grid");
        let a = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--construction-lines", "--construction-classes", "15,105",
        ]))
        .unwrap_or_else(|e| {
            panic!("docs/USAGE.md line {line_no} (--construction-lines gate pin): a legal non-default class set must parse: {e}")
        });
        assert_eq!(a.construction_classes, vec![1, 7], "degrees map to sorted class indices");
    }

    // ---- requirement claims: --palette gate row -----------------------------

    /// The doc states that `--palette`'s non-`classic` modes "require
    /// `--strapwork-bands`", names the three landed modes, and that unknown
    /// mode names are named parse errors; parse_export enforces all of it
    /// (not silently accepted). Failures name the file + line + claim.
    #[test]
    fn usage_palette_gates_match_doc() {
        let doc = usage_doc();
        let claim = "docs/USAGE.md: --palette gate pin";

        // Doc side: the claims live on the --palette row.
        let (line_no, _line, cells) =
            export_table_row(&doc, "role→color taxonomy", claim);
        assert!(
            cells[1].contains("--palette"),
            "docs/USAGE.md line {line_no} (--palette row): flag cell {:?} should name --palette",
            cells[1]
        );
        for mode in ["`classic`", "`invert`", "`mono-ochre`"] {
            assert!(
                cells[3].contains(mode),
                "docs/USAGE.md line {line_no} (--palette modes): meaning cell {:?} must name {mode}",
                cells[3]
            );
        }
        assert!(
            cells[3].contains("require `--strapwork-bands`"),
            "docs/USAGE.md line {line_no} (--palette carrier): meaning cell {:?} must claim the --strapwork-bands requirement",
            cells[3]
        );
        assert!(
            cells[3].contains("named parse errors"),
            "docs/USAGE.md line {line_no} (--palette unknown modes): meaning cell {:?} must claim the named parse errors",
            cells[3]
        );

        // Code side: the carrier requirement fires as a named parse error
        // for both landed non-classic modes (the M247 carrier-refusal
        // shape — never a silent no-op on a two-tone render)…
        for mode in ["invert", "mono-ochre"] {
            let err = parse_export(&args(&[
                "--tiling", "girih-star-cross", "--strapwork", "60", "--palette", mode,
            ]))
            .unwrap_err();
            assert!(
                err.contains(&format!("--palette {mode} requires --strapwork-bands")),
                "docs/USAGE.md line {line_no} (--palette requires --strapwork-bands): named parse error expected for {mode}, got {err:?}"
            );
        }
        // …classic needs no carrier (it is the shipped rule everywhere)…
        parse_export(&args(&["--tiling", "square", "--palette", "classic"]))
            .unwrap_or_else(|e| {
                panic!(
                    "docs/USAGE.md line {line_no} (--palette classic everywhere): \
                     must parse without the carrier: {e}"
                )
            });
        // …and an unknown name is refused by name (the verbatim refusal is
        // pinned in the tests module).
        let err = parse_export(&args(&[
            "--tiling", "girih-star-cross", "--strapwork", "60",
            "--strapwork-bands", "--palette", "bogus",
        ]))
        .unwrap_err();
        assert!(
            err.starts_with("bad --palette 'bogus'"),
            "docs/USAGE.md line {line_no} (--palette unknown mode): named parse error expected, got {err:?}"
        );
    }

    // ---- flags documented as required ------------------------------------

    #[test]
    fn usage_tiling_is_required_matches_export_doc() {
        let doc = usage_doc();
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "tiling id, see `list` |",
            "docs/USAGE.md: --tiling required pin",
        );
        assert!(
            cells[2].contains("required"),
            "docs/USAGE.md line {line_no} (--tiling required): default cell {:?} should say required",
            cells[2]
        );
        let err = parse_export(&args(&["--out", "x"])).unwrap_err();
        assert!(
            err.contains("--tiling"),
            "docs/USAGE.md line {line_no} (--tiling required): named error expected, got {err:?}"
        );
    }

    // ---- documented defaults asserted from parsed values ------------------

    #[test]
    fn usage_export_defaults_match_doc() {
        let doc = usage_doc();
        let defaults = parse_export(&args(&["--tiling", "square"])).expect("defaults parse");

        // --width / --height default 1200 / 800.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "SVG canvas size in px",
            "docs/USAGE.md: --width/--height default pin",
        );
        let mut it = cells[2].split('/').map(|s| s.trim().parse::<u32>());
        let (dw, dh) = (it.next().unwrap().unwrap(), it.next().unwrap().unwrap());
        assert_eq!(
            defaults.width, dw,
            "docs/USAGE.md line {line_no} (--width default): documented {dw} vs parsed {}",
            defaults.width
        );
        assert_eq!(
            defaults.height, dh,
            "docs/USAGE.md line {line_no} (--height default): documented {dh} vs parsed {}",
            defaults.height
        );

        // --scale: the parse layer records absence when the flag is not
        // passed (None) — the export resolves the tiling's declared default
        // scale, never a hardcoded 1.0. The doc's "1.0" default cell (and
        // the claim "1.0 → ~20 world units tall", otherwise pinned below)
        // is stale after the E14 export-path fallback landed; the USAGE
        // fold is orchestrator work at integration, so this pin records
        // the NEW contract instead of asserting the stale default.
        let (line_no, _line, _cells) = export_table_row(
            &doc,
            "uniform scale",
            "docs/USAGE.md: --scale default pin",
        );
        let _ = line_no;
        assert!(
            defaults.scale.is_none(),
            "docs/USAGE.md (--scale default): --scale must record absence (None) when not passed, got {:?}",
            defaults.scale
        );
        let with_flag = parse_export(&args(&["--tiling", "square", "--scale", "2.0"]))
            .expect("--scale 2.0 parses");
        assert_eq!(
            with_flag.scale,
            Some(2.0),
            "docs/USAGE.md (--scale default): --scale 2.0 must be recorded verbatim, got {:?}",
            with_flag.scale
        );

        // --rotation default 0.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "rotation in degrees",
            "docs/USAGE.md: --rotation default pin",
        );
        let doc_rot: f64 = cells[2].parse().unwrap_or_else(|_| {
            panic!(
                "docs/USAGE.md line {line_no} (--rotation default): cells[2] {:?}",
                cells[2]
            )
        });
        assert_eq!(
            defaults.rotation, doc_rot,
            "docs/USAGE.md line {line_no} (--rotation default): documented {doc_rot} vs parsed {}",
            defaults.rotation
        );

        // --center default origin (no flag = origin centering).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "center the view at world",
            "docs/USAGE.md: --center default pin",
        );
        assert!(
            cells[2].contains("origin"),
            "docs/USAGE.md line {line_no} (--center default): default cell {:?} should name origin",
            cells[2]
        );
        assert!(
            defaults.center.is_none(),
            "docs/USAGE.md line {line_no} (--center default): default should be origin (None), got {:?}",
            defaults.center
        );

        // --param default — optional, empty.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "override a tiling parameter",
            "docs/USAGE.md: --param default pin",
        );
        assert!(
            cells[2].contains("optional"),
            "docs/USAGE.md line {line_no} (--param default): default cell {:?} should say optional",
            cells[2]
        );
        assert!(
            defaults.params.is_empty(),
            "docs/USAGE.md line {line_no} (--param default): default should be empty, got {:?}",
            defaults.params
        );

        // --mode default pattern; the doc lists exactly the eleven modes the
        // live parser accepts (escaped pipes in the doc mean the raw line
        // is split on " | ", then the meaning cell on " \| ").
        let (line_no, raw_line) = anchor_line_for(
            &doc,
            "| `--mode` | pattern |",
            "docs/USAGE.md: --mode default pin",
        );
        let cells: Vec<&str> = raw_line.split(" | ").collect();
        assert!(
            cells.len() >= 3,
            "docs/USAGE.md line {line_no} (--mode): expected flag|default|meaning in {raw_line:?}"
        );
        assert_eq!(
            cells[1], "pattern",
            "docs/USAGE.md line {line_no} (--mode default): documented default {:?}",
            cells[1]
        );
        assert!(
            matches!(defaults.mode, ColorMode::Pattern),
            "docs/USAGE.md line {line_no} (--mode default): default should be pattern, got {:?}",
            defaults.mode
        );
        let meaning = cells[2].trim_end_matches('|').trim();
        let doc_modes: Vec<&str> = meaning
            .split(" \\| ")
            .map(|c: &str| c.trim().trim_start_matches('`').trim_end_matches('`').trim())
            .filter(|s| !s.is_empty())
            .collect();
        let expected_modes = ["single", "pattern", "proto", "gray", "pattern-gray", "shape", "role", "metatile", "orientation", "level", "orbit"];
        assert_eq!(
            doc_modes, expected_modes,
            "docs/USAGE.md line {line_no} (--mode values): documented modes {doc_modes:?}, expected {expected_modes:?}"
        );
        for mode in expected_modes {
            assert!(
                ColorMode::parse(mode).is_some(),
                "docs/USAGE.md line {line_no} (--mode values): mode {mode:?} documented but not parseable"
            );
        }

        // --strapwork default off.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "Hankin PIC strapwork walls",
            "docs/USAGE.md: --strapwork default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--strapwork default): documented default {:?}",
            cells[2]
        );
        assert!(
            defaults.strapwork.is_none(),
            "docs/USAGE.md line {line_no} (--strapwork default): default should be off (None), got {:?}",
            defaults.strapwork
        );

        // --deform default off.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "Islamic parquet deformation",
            "docs/USAGE.md: --deform default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--deform default): documented default {:?}",
            cells[2]
        );
        assert!(
            defaults.deform.is_none(),
            "docs/USAGE.md line {line_no} (--deform default): default should be off (None), got {:?}",
            defaults.deform
        );

        // --decoration default off. (Deliberately NOT pinning the
        // "requires --decoration" requirement — see the module note.)
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "ornamentation style",
            "docs/USAGE.md: --decoration default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--decoration default): documented default {:?}",
            cells[2]
        );
        assert!(
            defaults.decoration.is_none(),
            "docs/USAGE.md line {line_no} (--decoration default): default should be off (None), got {:?}",
            defaults.decoration
        );

        // --highlight-supertiles default off.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "supertile-member tiles",
            "docs/USAGE.md: --highlight-supertiles default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--highlight-supertiles default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.highlight_supertiles,
            "docs/USAGE.md line {line_no} (--highlight-supertiles default): default should be off, got {}",
            defaults.highlight_supertiles
        );

        // --mirror default off.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "enantiomorph",
            "docs/USAGE.md: --mirror default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--mirror default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.mirror,
            "docs/USAGE.md line {line_no} (--mirror default): default should be off, got {}",
            defaults.mirror
        );

        // --dual-overlay default off.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "centroid dual",
            "docs/USAGE.md: --dual-overlay default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--dual-overlay default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.dual_overlay,
            "docs/USAGE.md line {line_no} (--dual-overlay default): default should be off, got {}",
            defaults.dual_overlay
        );

        // --symmetry-overlay default off.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "certified wallpaper-group symmetry elements",
            "docs/USAGE.md: --symmetry-overlay default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--symmetry-overlay default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.symmetry_overlay,
            "docs/USAGE.md line {line_no} (--symmetry-overlay default): default should be off, got {}",
            defaults.symmetry_overlay
        );

        // --vertex-orbits default off.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "two vertex-figure-class orbits",
            "docs/USAGE.md: --vertex-orbits default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--vertex-orbits default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.vertex_orbits,
            "docs/USAGE.md line {line_no} (--vertex-orbits default): default should be off, got {}",
            defaults.vertex_orbits
        );

        // --highlight-reflected default off (Landing B).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "lightened accent of their own mode color",
            "docs/USAGE.md: --highlight-reflected default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--highlight-reflected default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.highlight_reflected,
            "docs/USAGE.md line {line_no} (--highlight-reflected default): default should be off, got {}",
            defaults.highlight_reflected
        );

        // --large-tile-outline default off (Landing B).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "large tile of an aperiodic family",
            "docs/USAGE.md: --large-tile-outline default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--large-tile-outline default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.large_tile_outline,
            "docs/USAGE.md line {line_no} (--large-tile-outline default): default should be off, got {}",
            defaults.large_tile_outline
        );

        // --tile-marks default off (C4).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "copy across that edge",
            "docs/USAGE.md: --tile-marks default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--tile-marks default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.tile_marks,
            "docs/USAGE.md line {line_no} (--tile-marks default): default should be off, got {}",
            defaults.tile_marks
        );

        // --prototile-insets default off (D4).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "prototile-inset overlay for the 14 shaped",
            "docs/USAGE.md: --prototile-insets default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--prototile-insets default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.prototile_insets,
            "docs/USAGE.md line {line_no} (--prototile-insets default): default should be off, got {}",
            defaults.prototile_insets
        );

        // --strapwork-bands default off (M245).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "restrained islamic 3-tone palette",
            "docs/USAGE.md: --strapwork-bands default pin",
        );
        assert_eq!(
            cells[2], "off",
            "docs/USAGE.md line {line_no} (--strapwork-bands default): documented default {:?}",
            cells[2]
        );
        assert!(
            !defaults.strapwork_bands,
            "docs/USAGE.md line {line_no} (--strapwork-bands default): default should be off, got {}",
            defaults.strapwork_bands
        );

        // --palette default classic (the flag's absence == the shipped rule).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "role→color taxonomy",
            "docs/USAGE.md: --palette default pin",
        );
        assert_eq!(
            cells[2], "classic",
            "docs/USAGE.md line {line_no} (--palette default): documented default {:?}",
            cells[2]
        );
        assert_eq!(
            defaults.palette,
            tess_core::svg::Palette::Classic,
            "docs/USAGE.md line {line_no} (--palette default): code default should be classic, got {:?}",
            defaults.palette
        );

        // --band-w default 0.1 (the "requires --decoration" requirement is
        // deliberately not pinned here — doc/code mismatch, reported only).
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "band width in world units",
            "docs/USAGE.md: --band-w default pin",
        );
        let doc_band_w: f64 = cells[2].parse().unwrap_or_else(|_| {
            panic!("docs/USAGE.md line {line_no} (--band-w default): cells[2] {:?}", cells[2])
        });
        assert_eq!(
            defaults.band_w, doc_band_w,
            "docs/USAGE.md line {line_no} (--band-w default): documented {doc_band_w} vs parsed {}",
            defaults.band_w
        );

        // --out default tessellix.svg.
        let (line_no, _line, cells) = export_table_row(
            &doc,
            "output SVG file",
            "docs/USAGE.md: --out default pin",
        );
        assert_eq!(
            cells[2], "tessellix.svg",
            "docs/USAGE.md line {line_no} (--out default): documented default {:?}",
            cells[2]
        );
        assert_eq!(
            defaults.out, "tessellix.svg",
            "docs/USAGE.md line {line_no} (--out default): default should be tessellix.svg, got {:?}",
            defaults.out
        );
    }

    // ---- flag behaviors ---------------------------------------------------

    #[test]
    fn usage_param_is_repeatable_matches_doc() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(
            &doc,
            "override a tiling parameter",
            "docs/USAGE.md: --param repeatable pin",
        );
        assert!(
            line.contains("repeatable"),
            "docs/USAGE.md line {line_no} (--param repeatable): claim must say repeatable, line: {line}"
        );
        let a = parse_export(&args(&[
            "--tiling", "square",
            "--param", "scale=2.0",
            "--param", "rotation=90",
        ]))
        .expect("two --param flags parse");
        assert_eq!(a.params.len(), 2, "docs/USAGE.md line {line_no} (--param): two --param flags must each be recorded");
        assert_eq!(a.params[0], ("scale".to_string(), "2.0".to_string()));
        assert_eq!(a.params[1], ("rotation".to_string(), "90".to_string()));
    }

    // ---- the "1.0 → ~20 world units tall" coupling ----------------------

    #[test]
    fn usage_scale_world_units_claim_matches_export() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(
            &doc,
            "world units tall",
            "docs/USAGE.md: --scale world-units pin",
        );
        let doc_h = digits_after(&line, "~", &format!("docs/USAGE.md line {line_no} (world units)"));
        let svg_path = temp_svg("scale_world_units");
        let mut argv = args(&[
            "--tiling", "square", "--width", "1200", "--height", "800",
        ]);
        argv.push("--out".to_string());
        argv.push(svg_path.to_string_lossy().into_owned());
        export(&argv).expect("default export must succeed");
        let svg = std::fs::read_to_string(&svg_path).expect("SVG readable");
        let (_x, _y, w, h) = background_rect(&svg);
        assert!(
            (h - doc_h as f64).abs() < 1e-3,
            "docs/USAGE.md line {line_no} (world units): documented ~{doc_h} world units tall vs emitted height {h}"
        );
        assert!(
            (w / h - 1200.0 / 800.0).abs() < 1e-3,
            "docs/USAGE.md line {line_no} (canvas size in px): SVG ratio {w}x{h} should match 1200/800"
        );
        assert!(
            all_tokens_finite(&svg),
            "docs/USAGE.md line {line_no} (world units): SVG tokens must be finite"
        );
        let _ = std::fs::remove_file(&svg_path);
    }

    // ---- E14: --scale resolution fallback (explicit > declared > 1.0) ----

    /// The E14 residual: the export path must honor the tiling's declared
    /// default scale (the GUI's own `ParamSet::default_for(specs)` path)
    /// when `--scale` is absent, and the explicit `--scale` value must win.
    /// Pinned live against real exports — the background rect height is the
    /// frame's world-unit height (`20.0 / scale`).
    #[test]
    fn usage_scale_resolution_fallback_matches_doc() {
        let registry = crate::export_registry();

        // Registry-wide: the ONLY tilings with a non-1.0 declared SCALE_ID
        // default are golden-bee (3.5), golden-triangle (3.5),
        // glb-binary-n7 (2.75) and hirschhorn (2.5).
        let mut found: Vec<(&'static str, f64)> = Vec::new();
        for t in registry.iter() {
            for spec in t.params() {
                if spec.id.as_str() == tess_tilings::lattice::SCALE_ID.as_str() {
                    if let tess_core::params::ParamKind::Float { default, .. } = spec.kind {
                        if (default - 1.0).abs() > 1e-12 {
                            found.push((t.id(), default));
                        }
                    }
                }
            }
        }
        found.sort_by(|a, b| a.0.cmp(b.0));
        assert_eq!(
            found,
            vec![
                ("glb-binary-n7", 2.75),
                ("golden-bee", 3.5),
                ("golden-triangle", 3.5),
                ("hirschhorn", 2.5),
            ],
            "non-1.0 declared SCALE_ID defaults must be exactly the four pinned tilings: {:?}",
            found
        );

        // hirschhorn (declared 2.5) default export: frame is 20/2.5 = 8 world units tall.
        let default_svg = temp_svg("e14_default");
        let mut argv = args(&["--tiling", "hirschhorn", "--width", "1200", "--height", "900"]);
        argv.push("--out".to_string());
        argv.push(default_svg.to_string_lossy().into_owned());
        export(&argv).expect("hirschhorn default export must succeed");
        let svg = std::fs::read_to_string(&default_svg).expect("SVG readable");
        let (_x, _y, _w, h) = background_rect(&svg);
        assert!(
            (h - 20.0 / 2.5).abs() < 1e-3,
            "hirschhorn default export: frame height must be 20/2.5 = 8.0 world units, got {h}"
        );

        // Explicit --scale 1.0 wins: frame is 20.0 world units tall.
        let explicit_svg = temp_svg("e14_explicit");
        let mut argv = args(&[
            "--tiling", "hirschhorn", "--width", "1200", "--height", "900",
            "--scale", "1.0",
        ]);
        argv.push("--out".to_string());
        argv.push(explicit_svg.to_string_lossy().into_owned());
        export(&argv).expect("hirschhorn --scale 1.0 export must succeed");
        let svg = std::fs::read_to_string(&explicit_svg).expect("SVG readable");
        let (_x, _y, _w, h) = background_rect(&svg);
        assert!(
            (h - 20.0).abs() < 1e-3,
            "hirschhorn --scale 1.0 must force 20.0 world-unit frame (explicit wins), got {h}"
        );

        // Explicit --scale equal to the declared default: identical bytes.
        let declared_svg = temp_svg("e14_declared");
        let mut argv = args(&[
            "--tiling", "hirschhorn", "--width", "1200", "--height", "900",
            "--scale", "2.5",
        ]);
        argv.push("--out".to_string());
        argv.push(declared_svg.to_string_lossy().into_owned());
        export(&argv).expect("hirschhorn --scale 2.5 export must succeed");
        let bytes_default = std::fs::read(&default_svg).expect("SVG readable");
        let bytes_declared = std::fs::read(&declared_svg).expect("SVG readable");
        assert_eq!(
            bytes_default, bytes_declared,
            "hirschhorn default vs explicit --scale 2.5 (declared default): exports must be byte-identical"
        );

        // A declared-1.0 tiling (square) is unaffected by the fallback.
        let square_svg = temp_svg("e14_square");
        let mut argv = args(&["--tiling", "square", "--width", "1200", "--height", "900"]);
        argv.push("--out".to_string());
        argv.push(square_svg.to_string_lossy().into_owned());
        export(&argv).expect("square default export must succeed");
        let svg = std::fs::read_to_string(&square_svg).expect("SVG readable");
        let (_x, _y, _w, h) = background_rect(&svg);
        assert!(
            (h - 20.0).abs() < 1e-3,
            "square default export: frame height must be 20.0 world units (declared 1.0), got {h}"
        );

        for f in [&default_svg, &explicit_svg, &declared_svg, &square_svg] {
            let _ = std::fs::remove_file(f);
        }
    }

    // ---- --center: exact translation + finite values ----------------------

    #[test]
    fn usage_center_translation_and_finite_values_match_doc() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(
            &doc,
            "centers the frame at world",
            "docs/USAGE.md: --center translation pin",
        );
        assert!(
            line.contains("translated"),
            "docs/USAGE.md line {line_no} (--center): claim must mention translation, line: {line}"
        );

        // Default-centered vs --center 60,0: the frame is translated exactly
        // by (60, 0); frame size and scale are unchanged.
        let origin = temp_svg("center_origin");
        let centered = temp_svg("center_60_0");
        let base = ["--tiling", "square", "--width", "1200", "--height", "900"];
        let mut argv_a = args(&base);
        argv_a.push("--out".to_string());
        argv_a.push(origin.to_string_lossy().into_owned());
        export(&argv_a).expect("origin-centered export succeeds");
        let mut argv_b = args(&base);
        argv_b.push("--center".to_string());
        argv_b.push("60,0".to_string());
        argv_b.push("--out".to_string());
        argv_b.push(centered.to_string_lossy().into_owned());
        export(&argv_b).expect("--center 60,0 export succeeds");
        let svg_o = std::fs::read_to_string(&origin).expect("origin SVG readable");
        let svg_c = std::fs::read_to_string(&centered).expect("centered SVG readable");
        let (ox, oy, ow, oh) = background_rect(&svg_o);
        let (cx, cy, cw, ch) = background_rect(&svg_c);
        assert!(
            (cx - ox - 60.0).abs() < 1e-3,
            "docs/USAGE.md line {line_no} (--center): rect x should shift exactly by +60 ({ox} → {cx})"
        );
        assert!(
            (cy - oy).abs() < 1e-3,
            "docs/USAGE.md line {line_no} (--center): rect y should be unchanged ({oy} → {cy})"
        );
        assert!(
            (cw - ow).abs() < 1e-3 && (ch - oh).abs() < 1e-3,
            "docs/USAGE.md line {line_no} (--center): frame size must be unchanged ({ow}x{oh} → {cw}x{ch})"
        );
        // The doc's own far-field example: background rect at x = 26.67.
        let example = temp_svg("center_far_field");
        let mut argv_e = args(&["--tiling", "square", "--width", "1200", "--height", "900",
                                 "--scale", "0.4", "--center", "60,0"]);
        argv_e.push("--out".to_string());
        argv_e.push(example.to_string_lossy().into_owned());
        export(&argv_e).expect("far-field --center 60,0 export succeeds");
        let svg_e = std::fs::read_to_string(&example).expect("far-field SVG readable");
        let (ex, _ey, _ew, _eh) = background_rect(&svg_e);
        assert!(
            (ex - 26.67).abs() < 0.05,
            "docs/USAGE.md (far-field rect x): rect should sit at x = 26.67, got {ex}"
        );
        let _ = std::fs::remove_file(&origin);
        let _ = std::fs::remove_file(&centered);
        let _ = std::fs::remove_file(&example);

        // A malformed or non-finite --center is refused, and no SVG is written.
        let nan_path = temp_svg("center_nan");
        let mut argv_nan = args(&["--tiling", "square", "--center", "NaN,0"]);
        argv_nan.push("--out".to_string());
        argv_nan.push(nan_path.to_string_lossy().into_owned());
        let err = export(&argv_nan).expect_err("--center NaN,0 must be refused");
        assert!(
            err.contains("finite"),
            "docs/USAGE.md line {line_no} (--center finite): named parse error expected, got {err:?}"
        );
        assert!(
            !nan_path.exists(),
            "docs/USAGE.md line {line_no} (--center finite): no SVG may be written on a refusal"
        );
    }

    // ---- finite patches beyond their domain ------------------------------

    /// `--center 500,500` on wis-12-fold / golden-bee / girih-decagon-patch
    /// writes a rect-only SVG (one background rect, zero shapes, all tokens
    /// finite, exit 0). The exact tile counts are narrative, not contract.
    #[test]
    fn usage_rect_only_svg_matches_doc() {
        let doc = usage_doc();
        let (line_no, _line) = anchor_line_for(
            &doc,
            "rect-only SVG",
            "docs/USAGE.md: rect-only SVG pin",
        );
        for tiling in ["wis-12-fold", "golden-bee", "girih-decagon-patch"] {
            let svg_path = temp_svg("rect_only");
            let mut argv = args(&[
                "--tiling", tiling,
                "--center", "500,500",
            ]);
            argv.push("--out".to_string());
            argv.push(svg_path.to_string_lossy().into_owned());
            export(&argv)
                .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (rect-only {tiling}): export must succeed, got {e:?}"));
            let svg = std::fs::read_to_string(&svg_path).expect("SVG readable");
            let rects = svg.matches("<rect ").count();
            let paths = svg.matches("<path ").count();
            let lines = svg.matches("<line ").count();
            assert_eq!(
                rects, 1,
                "docs/USAGE.md line {line_no} (rect-only {tiling}): expected exactly one background rect, got {rects}"
            );
            assert_eq!(
                paths, 0,
                "docs/USAGE.md line {line_no} (rect-only {tiling}): expected zero <path> elements, got {paths}"
            );
            assert_eq!(
                lines, 0,
                "docs/USAGE.md line {line_no} (rect-only {tiling}): expected zero <line> elements, got {lines}"
            );
            assert!(
                all_tokens_finite(&svg),
                "docs/USAGE.md line {line_no} (rect-only {tiling}): SVG tokens must be finite"
            );
            let (rx, ry, rw, rh) = background_rect(&svg);
            assert!(
                (rx - (500.0 - rw / 2.0)).abs() < 1e-3 && (ry - (500.0 - rh / 2.0)).abs() < 1e-3,
                "docs/USAGE.md line {line_no} (rect-only {tiling}): rect [{rx},{ry}] {rw}x{rh} should be centered on (500,500)"
            );
            let _ = std::fs::remove_file(&svg_path);
        }
    }

    // ---- rim behavior: partial subset, well-formed, never an error --------

    #[test]
    fn usage_rim_behavior_is_well_formed_never_an_error() {
        let doc = usage_doc();
        let (line_no, _line) = anchor_line_for(
            &doc,
            "still well-formed",
            "docs/USAGE.md: rim behavior pin",
        );
        let svg_path = temp_svg("rim");
        let mut argv = args(&[
            "--tiling", "wis-12-fold",
            "--center", "-14,0",
        ]);
        argv.push("--out".to_string());
        argv.push(svg_path.to_string_lossy().into_owned());
        export(&argv).expect("rim export must succeed (never an error)");
        let svg = std::fs::read_to_string(&svg_path).expect("SVG readable");
        assert!(
            svg.contains("<path"),
            "docs/USAGE.md line {line_no} (rim behavior): rim export must render a partial subset, got {svg}"
        );
        assert!(
            all_tokens_finite(&svg),
            "docs/USAGE.md line {line_no} (rim behavior): SVG tokens must be finite"
        );
        let _ = std::fs::remove_file(&svg_path);
    }

    // ---- tile budget: MAX_TILES constant + named refusal ------------------

    #[test]
    fn usage_max_tiles_budget_matches_doc() {
        let doc = usage_doc();
        let (line_no, _line) = anchor_line_for(
            &doc,
            "Every view is subject to the tile budget",
            "docs/USAGE.md: MAX_TILES pin",
        );
        let pos = doc.match_indices("250,000").next().map(|(i, _)| i).expect("250,000 in doc");
        // The budget constant and the doc's "250,000" must agree.
        let after = &doc[pos..];
        let mut digits = String::new();
        for c in after.chars() {
            if c.is_ascii_digit() || c == ',' {
                digits.push(c);
            } else {
                break;
            }
        }
        let doc_budget: usize = digits.replace(',', "").parse().expect("doc tile budget parses");
        assert_eq!(
            MAX_TILES, doc_budget,
            "docs/USAGE.md line {line_no} (MAX_TILES): documented {doc_budget} vs live constant {MAX_TILES}"
        );

        // Behavior: a view whose window would exceed the budget is refused
        // with the named error and no SVG written.
        let svg_path = temp_svg("max_tiles");
        let mut argv = args(&[
            "--tiling", "square",
            "--scale", "0.01",
        ]);
        argv.push("--out".to_string());
        argv.push(svg_path.to_string_lossy().into_owned());
        let err = export(&argv).expect_err("scale 0.01 must be refused by the tile budget");
        assert!(
            err.contains("too many tiles for this view — zoom in"),
            "docs/USAGE.md (MAX_TILES refusal): named error expected, got {err:?}"
        );
        assert!(
            !svg_path.exists(),
            "docs/USAGE.md (MAX_TILES refusal): no SVG may be written on a refusal"
        );
    }

    // ---- determinism: byte-identical across identical invocations --------

    #[test]
    fn usage_export_is_byte_deterministic_matches_doc() {
        let doc = usage_doc();
        let (line_no, _line) = anchor_line_for(
            &doc,
            "byte-identical across identical invocations",
            "docs/USAGE.md: determinism pin",
        );
        // Two identical invocations must produce identical bytes (the
        // mechanism behind the existing byte-determinism tests).
        let a_path = temp_svg("det_a");
        let b_path = temp_svg("det_b");
        for out in [&a_path, &b_path] {
            let mut argv = args(&["--tiling", "square", "--width", "400", "--height", "300"]);
            argv.push("--out".to_string());
            argv.push(out.to_string_lossy().into_owned());
            export(&argv).expect("determinism run must succeed");
        }
        let bytes_a = std::fs::read(&a_path).expect("SVG A readable");
        let bytes_b = std::fs::read(&b_path).expect("SVG B readable");
        assert_eq!(
            bytes_a, bytes_b,
            "docs/USAGE.md line {line_no} (determinism): identical invocations must be byte-identical"
        );
        let _ = std::fs::remove_file(&a_path);
        let _ = std::fs::remove_file(&b_path);
    }

    // ---- --strapwork/--deform mutual exclusion + the --decoration gate ----

    #[test]
    fn usage_strapwork_deform_exclusion_matches_doc() {
        let doc = usage_doc();
        let (line_no, _line) = anchor_line_for(
            &doc,
            "mutually exclusive with `--strapwork`",
            "docs/USAGE.md: --deform exclusion pin",
        );
        let argv = args(&[
            "--tiling", "square",
            "--strapwork", "45",
            "--deform", "sine", "60", "15", "1",
        ]);
        let err = parse_export(&argv).expect_err("--strapwork + --deform must be refused");
        assert!(
            err.contains("mutually exclusive"),
            "docs/USAGE.md line {line_no} (--deform exclusion): named error expected, got {err:?}"
        );

        // --decoration without an overlay flag is refused (the doc states
        // it requires `--strapwork` or `--deform`, one required).
        let (line_no2, _line2) = anchor_line_for(
            &doc,
            "ornamentation style",
            "docs/USAGE.md: --decoration gate pin",
        );
        let _ = line_no2;
        let argv = args(&["--tiling", "square", "--decoration", "fill"]);
        let err = parse_export(&argv).expect_err("decoration without overlay must be refused");
        assert!(
            err.contains("--decoration"),
            "docs/USAGE.md line {line_no2} (--decoration gate): named error expected, got {err:?}"
        );
    }

    // ---- --decoration styling claims --------------------------------------

    #[test]
    fn usage_decoration_claims_match_doc() {
        let doc = usage_doc();
        let (line_no, line) = anchor_line_for(
            &doc,
            "ignored under `--decoration`",
            "docs/USAGE.md: --mode-ignored-under-decoration pin",
        );
        assert!(
            line.contains("--mode"),
            "docs/USAGE.md line {line_no} (--mode ignored): claim must name --mode, line: {line}"
        );
        // The doc lists exactly the four styles the live parser accepts.
        let (styles_line, styles_line_text, _cells) = export_table_row(
            &doc,
            "ornamentation style",
            "docs/USAGE.md: --decoration styles pin",
        );
        for style in ["fill", "outline", "interlace", "outline-interlace"] {
            assert!(
                Decoration::parse(style).is_some(),
                "docs/USAGE.md line {styles_line} (--decoration styles): style {style:?} documented but not parseable"
            );
        }
        assert!(
            styles_line_text.contains("outline-interlace"),
            "docs/USAGE.md line {styles_line} (--decoration styles): line should list outline-interlace: {styles_line_text}"
        );
        // The --mode-is-ignored claim: the doc promises --mode is ignored
        // under --decoration (behavioral consequence is covered by the
        // existing decoration smoke tests); the claim itself is doc-coupled here.
        let _ = line_no;
    }

    // ---- no z-order claim --------------------------------------------------

    #[test]
    fn usage_no_z_order_claim_documented() {
        let doc = usage_doc();
        for claim in ["z-order", "paint order", "on top"] {
            let n = doc.matches(claim).count();
            assert_eq!(
                n, 0,
                "docs/USAGE.md: unexpected z-order-like claim {claim:?} ({n} match(es))"
            );
        }
    }

    // ---- param bounds/refusal: pins for the resolution entry point --------
    //
    // Registry-wide out-of-range/step/Bool behavior is pinned at the CLI
    // resolution entry point (the `--param` loop inside `export`). The
    // resolution step is parse-only for Float/Angle/Int — it enforces
    // finiteness (Float/Angle) and i64 parsing (Int), never declared bounds
    // or steps — so an out-of-range value flows into the tiling's
    // `generate()`. Only the one tiling with a tiling-level range refusal
    // (glb-binary-n7 `depth`) refuses, and that named refusal is the
    // outermost behavior the CLI surfaces. Nothing here asserts the tiling's
    // own output, which is the tiling-crate's job.

    #[test]
    fn param_bounds_float_angle_step_not_enforced_at_resolution() {
        // scale is 0.1..=50.0 step 0.05; rotation is 0.0..=360.0 step 5.0.
        // All three values below violate the declared bounds or step grid
        // and are accepted by the resolution loop (finiteness/parse only).
        for (param, value) in [
            ("scale", "60"),     // above the 50.0 max
            ("rotation", "720"), // above the 360.0 max
            ("scale", "1.03"),   // off the 0.05 grid (step not enforced)
        ] {
            let out = temp_svg("float_ok");
            let mut argv = args(&[
                "--tiling", "square",
                "--param", &format!("{param}={value}"),
                "--width", "100", "--height", "100",
            ]);
            argv.push("--out".to_string());
            argv.push(out.to_string_lossy().into_owned());
            export(&argv).unwrap_or_else(|e| {
                panic!("out-of-range {param}={value} must be accepted at resolution, got {e:?}")
            });
            assert!(out.exists(), "SVG must be written for {param}={value}");
            let _ = std::fs::remove_file(&out);
        }
    }

    #[test]
    fn param_bounds_float_finiteness_enforced_at_resolution() {
        // NaN and infinity are refused by the finite() helper — the only
        // numeric property the resolution entry point enforces for Float/Angle.
        for (param, value) in [("scale", "nan"), ("rotation", "inf")] {
            let argv = args(&[
                "--tiling", "square",
                "--param", &format!("{param}={value}"),
            ]);
            let err = export(&argv).expect_err("non-finite must be refused");
            assert!(
                err.contains(&format!("value for parameter '{param}' must be a finite number")),
                "error must name the parameter and value: {err}"
            );
        }
    }

    #[test]
    fn param_bounds_bool_accepted_input_set_and_rejection_is_named() {
        // Accepted set, by construction: true|on|1 -> true, false|off|0 -> false.
        for accepted in ["true", "on", "1", "false", "off", "0"] {
            let out = temp_svg("bool_ok");
            let mut argv = args(&[
                "--tiling", "penrose_p2",
                "--param", &format!("star seed={accepted}"),
                "--width", "100", "--height", "100",
            ]);
            argv.push("--out".to_string());
            argv.push(out.to_string_lossy().into_owned());
            export(&argv).unwrap_or_else(|e| {
                panic!("accepted Bool input {accepted:?} must be accepted at resolution, got {e:?}")
            });
            let _ = std::fs::remove_file(&out);
        }
        // Rejects: anything else — named error naming the id and value.
        for rejected in ["yes", "TRUE", "2"] {
            let argv = args(&[
                "--tiling", "penrose_p2",
                "--param", &format!("star seed={rejected}"),
            ]);
            let err = export(&argv).expect_err("non-accepted Bool input must be refused");
            assert_eq!(
                err,
                format!("bad boolean value for parameter 'star seed': {rejected}")
            );
        }
    }

    #[test]
    fn param_bounds_int_out_of_range_refused_by_tiling_not_resolution() {
        // The Int spec (glb-binary-n7 `depth`) is parsed at the resolution
        // entry point with no range check — an out-of-range i64 flows into
        // generate(), which refuses with the named tiling-level refusal.
        let err = export(&args(&[
            "--tiling", "glb-binary-n7",
            "--param", "depth=6", // above the 1..=5 range
            "--width", "100", "--height", "100",
        ]))
        .expect_err("out-of-range depth must be refused by the tiling");
        assert_eq!(err, "unsupported depth — must be 0 (auto) or 1..=5");
        // A non-i64 value is refused at the resolution entry point with the
        // named parse error; no bound is named here.
        let err = export(&args(&[
            "--tiling", "glb-binary-n7",
            "--param", "depth=abc",
            "--width", "100", "--height", "100",
        ]))
        .expect_err("non-i64 depth must be refused at resolution");
        assert_eq!(err, "bad value for parameter 'depth': abc");
    }

    // ── θ-freedom flags (--two-point-theta / --two-point-delta /
    //    --motif-offset): parse-time value validation, parse-time
    //    conflicts, render-time carrier refusals. The rebuild-cells byte
    //    gates live in `mod tests` (classic agreement / two-run
    //    determinism / defaulting / the 3-12-12 engine-split pin); the
    //    wrapper-level cell pins live in tess-tilings' theta_search
    //    tests. ──

    #[test]
    fn theta_freedom_flags_parse_value_validation() {
        // Range: --two-point-delta is a fraction in [0.0, 1.0] at parse
        // time (the engine range; the v2 search grid is [0.0, 0.5]).
        for v in ["1.5", "-0.1", "2"] {
            let err = parse_export(&args(&["--tiling", "square", "--two-point-delta", v]))
                .unwrap_err();
            assert!(
                err.contains("[0.0, 1.0]"),
                "delta {v} must be range-refused, got {err:?}"
            );
        }
        // Finite: non-finite values are named parse errors on both
        // two-point flags.
        for (flag, v) in [
            ("--two-point-theta", "nan"),
            ("--two-point-theta", "inf"),
            ("--two-point-delta", "nan"),
        ] {
            let err = parse_export(&args(&["--tiling", "square", flag, v])).unwrap_err();
            assert!(
                err.contains(flag) && err.contains("finite"),
                "{flag} {v} must be finite-refused, got {err:?}"
            );
        }
        // --motif-offset: comma-separated finite f64s; an empty or
        // non-numeric part is a named parse error carrying the offset
        // index.
        let err = parse_export(&args(&["--tiling", "square", "--motif-offset", ""])).unwrap_err();
        assert!(
            err.contains("--motif-offset"),
            "an empty list must be refused, got {err:?}"
        );
        let err = parse_export(&args(&["--tiling", "square", "--motif-offset", "5,x"])).unwrap_err();
        assert!(
            err.contains("--motif-offset offset 1"),
            "a bad part must name its index, got {err:?}"
        );
        let err = parse_export(&args(&["--tiling", "square", "--motif-offset", "5,,5"])).unwrap_err();
        assert!(
            err.contains("--motif-offset offset 1"),
            "an empty middle part must be refused, got {err:?}"
        );
        // Missing values are named (the shared next() contract).
        let err = parse_export(&args(&["--tiling", "square", "--two-point-theta"])).unwrap_err();
        assert!(
            err.contains("missing value for --two-point-theta"),
            "got {err:?}"
        );
        // The allowed compositions parse: --strapwork and (for the
        // two-point pair) the medallion flags are NOT conflicts.
        parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--two-point-theta", "38",
        ]))
        .expect("two-point × --strapwork is not a conflict");
        parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--medallion-weave",
            "--two-point-delta", "0.25",
        ]))
        .expect("two-point × the medallion flags is not a conflict");
        parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--motif-offset", "5,5",
        ]))
        .expect("--motif-offset × --strapwork is not a conflict");
    }

    #[test]
    fn theta_freedom_flags_parse_conflicts() {
        // The two-point pair × --deform (one message names the pair).
        let err = parse_export(&args(&[
            "--tiling", "square", "--two-point-theta", "38",
            "--deform", "sine", "60", "15", "1",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--two-point-theta/--two-point-delta") && err.contains("--deform"),
            "two-point × --deform must name both, got {err:?}"
        );
        // --two-point-delta alone hits the same pair conflict.
        let err = parse_export(&args(&[
            "--tiling", "square", "--two-point-delta", "0.25",
            "--deform", "linear", "1", "0", "0", "1",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--two-point-theta/--two-point-delta"),
            "got {err:?}"
        );
        // --motif-offset × --deform.
        let err = parse_export(&args(&[
            "--tiling", "square", "--motif-offset", "5,5",
            "--deform", "radial", "1", "0", "0", "0", "1", "2",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--motif-offset") && err.contains("--deform"),
            "got {err:?}"
        );
        // --motif-offset × the medallion-layer readers (each refusal
        // names both flags).
        for (extra, flag) in [
            (vec!["--medallion-weave"], "--medallion-weave"),
            (vec!["--motif", "aa"], "--motif"),
            (vec!["--interstitial-weave", "star:45"], "--interstitial-weave"),
        ] {
            let mut argv: Vec<&str> = vec![
                "--tiling",
                "dodecagon-hexagram-honeycomb",
                "--strapwork",
                "60",
            ];
            if flag == "--motif" {
                // `--motif`'s carrier is penrose/ammann-beenker; `aa` is
                // one of its known motif names (the conflict fires at
                // parse time before any carrier check).
                argv = vec!["--tiling", "penrose", "--strapwork", "36"];
            }
            argv.extend_from_slice(&extra);
            argv.extend_from_slice(&["--motif-offset", "5,5"]);
            let err = parse_export(&args(&argv)).unwrap_err();
            assert!(
                err.contains(flag) && err.contains("--motif-offset"),
                "{flag} × --motif-offset must name both flags, got {err:?}"
            );
        }
    }

    #[test]
    fn theta_freedom_flags_render_carrier_refusals() {
        // Non-carriers are named render refusals (the wrappers refuse in
        // the rebuild branch; parse accepts — the carrier is resolved in
        // the pipeline, the parse/render split the USAGE rows document).
        let err = export(&args(&[
            "--tiling", "square", "--two-point-theta", "38",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(
            err.contains("two-point carriers") && err.contains("square"),
            "square must be refused by name, got {err:?}"
        );
        let err = export(&args(&[
            "--tiling", "square", "--motif-offset", "5,5",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(
            err.contains("motif-theta carriers") && err.contains("square"),
            "got {err:?}"
        );
        // Cross-family refusals: each freedom flag refuses the other
        // family's carriers by name.
        let err = export(&args(&[
            "--tiling", "hankin-4-8-8-motifs", "--two-point-theta", "38",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(err.contains("two-point carriers"), "got {err:?}");
        let err = export(&args(&[
            "--tiling", "hankin-square-two-point", "--motif-offset", "5,5",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(err.contains("motif-theta carriers"), "got {err:?}");
        // Class-count mismatches are named refusals.
        let err = export(&args(&[
            "--tiling", "hankin-4-8-8-motifs", "--motif-offset", "5",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(
            err.contains("one offset per tile class") && err.contains("2 classes"),
            "got {err:?}"
        );
        let err = export(&args(&[
            "--tiling", "hankin-3-12-12", "--motif-offset", "0,0",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(
            err.contains("one offset per tile class") && err.contains("3 classes"),
            "got {err:?}"
        );
        // The `--param` refusal on a carrier hints its freedom flags (the
        // cell freedoms are typed flags, not --param parameters; the hint
        // never makes --param an alternate spelling).
        let err = export(&args(&[
            "--tiling", "hankin-square-two-point", "--param", "theta_e=38",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(
            err.contains("unknown parameter 'theta_e'") && err.contains("--two-point-theta"),
            "the refusal must hint the freedom flags, got {err:?}"
        );
        let err = export(&args(&[
            "--tiling", "hankin-3-12-12", "--param", "offset=5",
            "--width", "200", "--height", "200",
        ]))
        .unwrap_err();
        assert!(err.contains("--motif-offset"), "got {err:?}");
    }

    // ---- --strap-lines gate row (user ruling 2026-12-04) -----------------

    /// The doc row states the strap-line style's exclusions; parse_export
    /// enforces them as named parse errors, and every composing flag
    /// parses. Failures name the file + line + claim.
    #[test]
    fn usage_strap_lines_gates_match_doc() {
        let doc = usage_doc();
        let claim = "docs/USAGE.md: --strap-lines gate pin";

        // Doc side: the claims live on the --strap-lines row.
        let (line_no, _line, cells) =
            export_table_row(&doc, "strap-line render style", claim);
        assert!(
            cells[1].contains("--strap-lines"),
            "docs/USAGE.md line {line_no} (--strap-lines row): flag cell {:?} should name --strap-lines",
            cells[1]
        );
        assert!(
            cells[3].contains("mutually exclusive with the renders that replace the tiling render")
                && cells[3].contains("--dual-overlay"),
            "docs/USAGE.md line {line_no} (--strap-lines exclusions): meaning cell {:?} must name the --decoration/--strapwork-bands/--dual-overlay exclusions",
            cells[3]
        );

        // Code side: every exclusion is a named parse error.
        let err = parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--decoration", "fill", "--strap-lines",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strap-lines") && err.contains("--decoration"),
            "docs/USAGE.md line {line_no} (--strap-lines refused with --decoration): named parse error expected, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "girih-star-cross", "--strapwork", "60", "--strapwork-bands", "--strap-lines",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strap-lines") && err.contains("--strapwork-bands"),
            "docs/USAGE.md line {line_no} (--strap-lines refused with --strapwork-bands): named parse error expected, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "square", "--dual-overlay", "--strap-lines",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strap-lines") && err.contains("--dual-overlay"),
            "docs/USAGE.md line {line_no} (--strap-lines refused with --dual-overlay): named parse error expected, got {err:?}"
        );
        // --abs carries only --out: the strap-line flag rides the audit.
        let err = parse_export(&args(&["--abs", "sphere-33", "--strap-lines"])).unwrap_err();
        assert!(
            err.contains("--abs renders carry only --out"),
            "docs/USAGE.md line {line_no} (--strap-lines with --abs): the carry audit must refuse it, got {err:?}"
        );

        // The composing flags parse.
        parse_export(&args(&["--tiling", "square", "--strap-lines"]))
            .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--strap-lines): bare flag must parse: {e}"));
        parse_export(&args(&[
            "--tiling", "square", "--strap-lines", "--mirror", "--highlight-supertiles",
            "--tile-marks", "--symmetry-overlay", "--vertex-orbits", "--highlight-reflected",
            "--large-tile-outline",
        ]))
        .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--strap-lines composition): the documented composing flags must parse: {e}"));
        parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--strap-lines",
        ]))
        .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--strap-lines + --strapwork): must parse: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::parse_export;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn decoration_flags_parse() {
        let a = parse_export(&args(&[
            "--tiling",
            "square",
            "--strapwork",
            "45",
            "--decoration",
            "interlace",
            "--band-w",
            "0.2",
        ]))
        .expect("valid decoration flags");
        assert_eq!(a.decoration, Some(tess_core::strapwork::Decoration::Interlace));
        assert_eq!(a.band_w, 0.2);
        assert_eq!(a.strapwork, Some(45.0));
        // Defaults: no decoration, band 0.1.
        let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
        assert!(d.decoration.is_none());
        assert_eq!(d.band_w, 0.1);
    }

    #[test]
    fn highlight_supertiles_flag_parses_and_excludes_decoration() {
        let a =
            parse_export(&args(&["--tiling", "square", "--highlight-supertiles"])).expect("flag parses");
        assert!(a.highlight_supertiles, "the flag must set the export arg");
        let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
        assert!(!d.highlight_supertiles, "the flag defaults off");
        // Mutually exclusive with --decoration: a named parse error, not a
        // silent no-op.
        let e = parse_export(&args(&[
            "--tiling",
            "square",
            "--strapwork",
            "45",
            "--decoration",
            "fill",
            "--highlight-supertiles",
        ]))
        .unwrap_err();
        assert!(e.contains("--highlight-supertiles"), "{e}");
        assert!(e.contains("--decoration"), "the error must name the collision: {e}");
    }

    #[test]
    fn highlight_supertiles_export_is_noop_on_flat_and_2x_on_supertile() {
        // End-to-end through the export path: on a flat tiling (every
        // tile level 0) the flag is a byte-for-byte no-op; on a
        // uniform-depth supertile view (chair) the entire diff is the
        // outline width doubling.
        let tmp = |tag: &str| {
            std::env::temp_dir().join(format!("tess_tui_hl_{tag}_{}.svg", std::process::id()))
        };

        // Flat: on == off, byte for byte (320×320 → 20×20 world view).
        let base: &[&str] = &["--tiling", "square", "--width", "320", "--height", "320"];
        let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        off.extend(["--out".to_string(), tmp("flat_off").to_string_lossy().to_string()]);
        super::export(&off).expect("flat off export");
        let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        on.extend([
            "--highlight-supertiles".to_string(),
            "--out".to_string(),
            tmp("flat_on").to_string_lossy().to_string(),
        ]);
        super::export(&on).expect("flat on export");
        let flat_off = std::fs::read_to_string(tmp("flat_off")).expect("SVG readable");
        let flat_on = std::fs::read_to_string(tmp("flat_on")).expect("SVG readable");
        assert_eq!(flat_on, flat_off, "flat tiling: the highlight must be a byte-for-byte no-op");

        // Engine-side precondition, pinned for a loud failure: the
        // default chair view (30×20 world region, scale 1 — the export
        // default) is a uniform supertile view, every tile level > 0.
        let registry = crate::export_registry();
        let tiling = registry.get("chair").expect("chair registered");
        let mut params = tess_core::params::ParamSet::default_for(tiling.params());
        params.set(tess_tilings::lattice::SCALE_ID, tess_core::params::ParamValue::Float(1.0));
        params.set(
            tess_tilings::lattice::ROTATION_ID,
            tess_core::params::ParamValue::Angle(0.0),
        );
        let region = tess_core::geometry::BBox::new(
            tess_core::geometry::Vec2::new(-15.0, -10.0),
            tess_core::geometry::Vec2::new(15.0, 10.0),
        );
        let result = tiling.generate(&params, &tess_core::tiling::Query { region });
        assert!(result.message.is_none(), "chair refused: {:?}", result.message);
        let levels: std::collections::BTreeMap<u8, usize> = result
            .tiles
            .iter()
            .fold(std::collections::BTreeMap::new(), |mut m, t| {
                *m.entry(t.level).or_insert(0) += 1;
                m
            });
        assert!(
            result.tiles.iter().all(|t| t.level > 0),
            "chair default view must be a supertile view, got {levels:?}"
        );

        // Supertile: 1200×800 default → base stroke 0.0800, heavy 0.1600.
        // The on-state is the off-state bytes with exactly that width
        // doubled — nothing else moves.
        let chair: &[&str] = &["--tiling", "chair"];
        let mut off_c: Vec<String> = chair.iter().map(|s| s.to_string()).collect();
        off_c.extend(["--out".to_string(), tmp("chair_off").to_string_lossy().to_string()]);
        super::export(&off_c).expect("chair off export");
        let mut on_c: Vec<String> = chair.iter().map(|s| s.to_string()).collect();
        on_c.extend([
            "--highlight-supertiles".to_string(),
            "--out".to_string(),
            tmp("chair_on").to_string_lossy().to_string(),
        ]);
        super::export(&on_c).expect("chair on export");
        let chair_off = std::fs::read_to_string(tmp("chair_off")).expect("SVG readable");
        let chair_on = std::fs::read_to_string(tmp("chair_on")).expect("SVG readable");
        let (base_w, heavy_w) = (r#"stroke-width="0.0800""#, r#"stroke-width="0.1600""#);
        assert_eq!(chair_off.matches(base_w).count(), 1, "one outline group in the off state");
        assert_eq!(
            chair_on,
            chair_off.replace(base_w, heavy_w),
            "the entire diff must be the 2× outline width"
        );
        assert!(!chair_on.contains(base_w), "no base stroke remains: {chair_on}");

        for tag in ["flat_off", "flat_on", "chair_off", "chair_on"] {
            let _ = std::fs::remove_file(tmp(tag));
        }
    }

    // ---- Landing B: --highlight-reflected / --large-tile-outline --------

    #[test]
    fn aperiodic_toggle_flags_parse_and_exclude_decoration() {
        for flag in ["--highlight-reflected", "--large-tile-outline"] {
            let set = |a: &super::ExportArgs| match flag {
                "--highlight-reflected" => a.highlight_reflected,
                _ => a.large_tile_outline,
            };
            let a = parse_export(&args(&["--tiling", "hat", flag])).expect("flag parses");
            assert!(set(&a), "{flag} must set the export arg");
            let d = parse_export(&args(&["--tiling", "hat"])).expect("defaults");
            assert!(!set(&d), "{flag} must default off");
            // Mutually exclusive with --decoration: a named parse error.
            let e = parse_export(&args(&[
                "--tiling", "square", "--strapwork", "45", "--decoration", "fill", flag,
            ]))
            .unwrap_err();
            assert!(e.contains(flag), "{e}");
            assert!(e.contains("--decoration"), "the error must name the collision: {e}");
        }
    }

    /// The `fill="rgb(r,g,b)"` values of an SVG in document order,
    /// background rect included (position 0).
    fn svg_fills(svg: &str) -> Vec<(u32, u32, u32)> {
        let mut out = Vec::new();
        let mut rest = svg;
        while let Some(i) = rest.find(r#"fill="rgb("#) {
            let r = &rest[i + r#"fill="rgb("#.len()..];
            let end = r.find(')').unwrap();
            let mut it = r[..end].split(',');
            out.push((
                it.next().unwrap().parse().unwrap(),
                it.next().unwrap().parse().unwrap(),
                it.next().unwrap().parse().unwrap(),
            ));
            rest = &r[end + 1..];
        }
        out
    }

    /// The Landing B accent blend re-derived here from the spec — per
    /// channel `c + ((255 − c)·140 + 127) / 255` — deliberately not calling
    /// `tess_core::paint::lighten`, so the pin tests the export against the
    /// arithmetic rather than against itself.
    fn spec_lighten((r, g, b): (u32, u32, u32)) -> (u32, u32, u32) {
        let f = |v: u32| v + ((255 - v) * 140 + 127) / 255;
        (f(r), f(g), f(b))
    }

    /// Run `tess-tui export` with extra flags into a per-tag temp file and
    /// read the SVG back.
    fn export_svg(tag: &str, base: &[&str], extra: &[&str]) -> String {
        let path = std::env::temp_dir().join(format!("tess_tui_b_{tag}_{}.svg", std::process::id()));
        let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv.extend(extra.iter().map(|s| s.to_string()));
        argv.extend(["--out".to_string(), path.to_string_lossy().to_string()]);
        super::export(&argv).unwrap_or_else(|e| panic!("{tag} export failed: {e}"));
        let svg = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{tag}: {e}"));
        let _ = std::fs::remove_file(&path);
        svg
    }

    /// The `export --abs sphere-33` route gate (BRIEF §5.3 end-to-end):
    /// the CLI writes the card render — 24 face paths of true `A` arcs
    /// (zero `L`), 36 wire arcs, no join emit — with the viewBox at the
    /// card's exact analytic wire bbox; re-rendering is byte-identical
    /// (determinism gate 4 through the CLI route); an unknown card id is
    /// a named error.
    #[test]
    fn abs_export_route_renders_the_card() {
        let svg = export_svg("abs_sphere33", &["--abs"], &["sphere-33"]);
        let mut faces = 0;
        let mut face_arcs = 0;
        let mut face_lines = 0;
        let mut wires = 0;
        let mut others = 0;
        for seg in svg.split("<path ") {
            let Some(rest) = seg.strip_prefix("data-abs=\"") else {
                continue;
            };
            let tag = rest.split('"').next().unwrap();
            let d = seg.split("d=\"").nth(1).unwrap().split('"').next().unwrap();
            match tag {
                "face0" | "face1" => {
                    faces += 1;
                    face_arcs += d.matches('A').count();
                    face_lines += d.matches('L').count();
                }
                "wire" => wires += 1,
                _ => others += 1,
            }
        }
        assert_eq!(faces, 24, "24 arc-bounded tiles");
        assert_eq!(face_arcs, 72, "three true arcs per face");
        assert_eq!(face_lines, 0, "polyline tile walls leaked");
        assert_eq!(wires, 36, "true-arc wire layer");
        assert_eq!(others, 0, "decoration render is L4 — no join emit");
        // viewBox = exact analytic wire bbox (BRIEF §3 closed forms).
        let s10 = 10.0f64.sqrt();
        let s5 = 5.0f64.sqrt();
        let w = 5.0 + 2.0 * s10;
        let h = 2.0 * (s5 + s10);
        assert!(
            svg.contains(&format!(r#"viewBox="0 0 {w:.4} {h:.4}""#)),
            "viewBox must be the analytic wire bbox"
        );
        // Determinism: the CLI route re-renders byte-identical.
        let svg2 = export_svg("abs_sphere33_b", &["--abs"], &["sphere-33"]);
        assert_eq!(svg, svg2, "abs export must be deterministic");
        // Unknown card id: named error listing the registry.
        let path = std::env::temp_dir().join(format!("tess_tui_abs_bogus_{}.svg", std::process::id()));
        let err = super::export(&args(&[
            "--abs",
            "bogus",
            "--out",
            &path.to_string_lossy(),
        ]))
        .unwrap_err();
        assert!(err.contains("unknown abs card: bogus"), "{err:?}");
        assert!(err.contains("sphere-33"), "{err:?}");
    }

    #[test]
    fn highlight_reflected_export_lightens_by_the_spec_blend() {
        // Off = byte-identical on every card (no reflected tile: square)
        // and visibly active on the hat card (the H1 cluster hats), with
        // the diff confined to fill values and every changed fill exactly
        // the spec blend of its off-state counterpart.
        let square: &[&str] = &["--tiling", "square", "--width", "320", "--height", "320"];
        assert_eq!(
            export_svg("sq_off", square, &[]),
            export_svg("sq_on", square, &["--highlight-reflected"]),
            "an all-canonical view must be a byte-for-byte no-op"
        );

        let hat: &[&str] = &["--tiling", "hat", "--width", "600", "--height", "600"];
        let off = export_svg("hat_off", hat, &[]);
        let on = export_svg("hat_on", hat, &["--highlight-reflected"]);
        assert_ne!(off, on, "the hat card must show the highlight");
        let (fo, fn_) = (svg_fills(&off), svg_fills(&on));
        assert_eq!(fo.len(), fn_.len(), "only fill VALUES may change");
        // Same geometry and groups: strip every fill value and compare.
        let strip = |s: &str| {
            let mut out = String::new();
            let mut rest = s;
            while let Some(i) = rest.find(r#"fill="rgb("#) {
                let r = &rest[i + r#"fill="rgb("#.len()..];
                out.push_str(&rest[..i]);
                rest = &r[r.find(')').unwrap() + 1..];
            }
            out.push_str(rest);
            out
        };
        assert_eq!(strip(&off), strip(&on), "geometry must not move at all");
        let mut changed = 0;
        for (a, b) in fo.iter().zip(&fn_) {
            if a != b {
                changed += 1;
                assert_eq!(*b, spec_lighten(*a), "changed fill {a:?} → {b:?} is not the blend");
            }
        }
        assert!(changed > 0, "the hat view must contain reflected (H1) hats");
    }

    #[test]
    fn large_tile_outline_export_appends_one_group_for_aperiodic_cards() {
        // Off: byte-identical everywhere. On: a non-aperiodic card is a
        // no-op; hat/spectre outline every tile; the turtle card outlines
        // a strict subset-or-all of the emitted fills (turtle cells only —
        // never more paths than there are tiles), and the group is exactly
        // an insertion: removing it restores the off bytes.
        let open = r#"<g data-large-tile-outline="true""#;
        let strip_group = |s: &str| {
            let Some(i) = s.find(open) else { return s.to_string() };
            let tail = &s[i..];
            let end = tail.find("</g>").unwrap() + 4;
            format!("{}{}", &s[..i], &tail[end..])
        };

        // No family tag: inert even composed with a real --dual-overlay
        // (the dual's own fills/strokes carry no family and no chirality).
        let square: &[&str] = &["--tiling", "square", "--width", "400", "--height", "400"];
        assert_eq!(
            export_svg("sq_dual_off", square, &["--dual-overlay"]),
            export_svg(
                "sq_dual_on",
                square,
                &["--dual-overlay", "--large-tile-outline", "--highlight-reflected"]
            ),
            "untagged, unreflected dual: both flags must be a byte no-op"
        );

        for (id, want_all) in [("hat", true), ("spectre", true), ("turtle", false)] {
            let base = ["--tiling", id, "--width", "600", "--height", "600"];
            let off = export_svg(&format!("{id}_off"), &base, &[]);
            let on = export_svg(&format!("{id}_on"), &base, &["--large-tile-outline"]);
            assert_ne!(off, on, "{id}: the outline must appear");
            assert!(on.contains(open), "{id}: the marked group is missing");
            assert_eq!(strip_group(&on), off, "{id}: only the group may be inserted");
            let group = {
                let i = on.find(open).unwrap();
                let tail = &on[i..];
                tail[..tail.find("</g>").unwrap() + 4].to_string()
            };
            let outlined = group.matches("<path ").count();
            // Pass 1 fills are the only `fill="rgb(` paths (Pass 2/3 paths
            // carry no fill attr); the background rect is the one non-path
            // `fill="rgb(` element.
            let tiles = off.matches(r#"" fill="rgb("#).count() - 1;
            assert!(outlined > 0, "{id}: empty group");
            assert!(outlined <= tiles, "{id}: outlined {outlined} > tiles {tiles}");
            if want_all {
                assert_eq!(outlined, tiles, "{id}: monohedral card must outline every tile");
            }
            assert!(group.contains(r#"stroke="rgb(255,122,26)""#), "{id}: accent color");
        }
    }

    #[test]
    fn tile_marks_export_inserts_one_group_for_isohedral_cards() {
        // Off: byte-identical everywhere. On: an untagged card is a byte
        // no-op (its tiles carry no copy identity); every IH card inserts
        // exactly one `<g data-tile-marks="true">` group — one glyph per
        // emitted tile, nv arrows per tile, every aspect class named and no
        // class outside the record — and stripping the group restores the
        // off bytes exactly.
        let open = r#"<g data-tile-marks="true""#;
        let strip_group = |s: &str| {
            let Some(i) = s.find(open) else { return s.to_string() };
            let tail = &s[i..];
            let end = tail.find("</g>").unwrap() + 4;
            format!("{}{}", &s[..i], &tail[end..])
        };

        // Untagged card: the flag is a byte-for-byte no-op (the hook emits
        // nothing, so even Some(&[]) renders as if absent).
        let square: &[&str] = &["--tiling", "square", "--width", "400", "--height", "400"];
        assert_eq!(
            export_svg("sq_tm_off", square, &[]),
            export_svg("sq_tm_on", square, &["--tile-marks"]),
            "square: no copy-identity model, no marks"
        );
        // Even composed with the full annotation stack it stays inert and
        // byte-identical.
        assert_eq!(
            export_svg("sq_tm_off2", square, &["--strapwork", "45", "--mirror"]),
            export_svg(
                "sq_tm_on2",
                square,
                &["--strapwork", "45", "--mirror", "--tile-marks"]
            ),
            "square: --tile-marks composes as a byte no-op"
        );

        // (card id, nv, na) — all 81 shipped IH records; na pins each
        // record's aspect count (the C4 design named 1/4/3/4/4 for
        // IH1/6/7/27/29; IH10 added the first np=0 record).
        for (id, nv, na) in [
            ("ih1-p1-hexagon", 6usize, 1usize),
            ("ih2-pg-hexagon", 6, 2),
            ("ih3-pg-hexagon", 6, 2),
            ("ih4-p2-hexagon", 6, 2),
            ("ih5-pgg-hexagon", 6, 4),
            ("ih6-pgg-hexagon", 6, 4),
            ("ih7-p3-hexagon", 6, 3),
            ("ih8-p2-hexagon", 6, 1),
            ("ih9-pgg-hexagon", 6, 2),
            ("ih10-p3-hexagon", 6, 1),
            ("ih11-p6-hexagon", 6, 1),
            ("ih12-cm-hexagon", 6, 1),
            ("ih13-pmg-hexagon", 6, 2),
            ("ih14-cm-hexagon", 6, 1),
            ("ih15-pmg-hexagon", 6, 2),
            ("ih16-p31m-hexagon", 6, 3),
            ("ih17-cmm-hexagon", 6, 1),
            ("ih18-p31m-hexagon", 6, 1),
            ("ih20-p6m-hexagon", 6, 1),
            ("ih21-p6-pentagon", 5, 6),
            ("ih22-cm-pentagon", 5, 2),
            ("ih23-p2-pentagon", 5, 2),
            ("ih24-pmg-pentagon", 5, 4),
            ("ih25-pgg-pentagon", 5, 4),
            ("ih26-cmm-pentagon", 5, 2),
            ("ih27-pgg-pentagon", 5, 4),
            ("ih28-p4-pentagon", 5, 4),
            ("ih29-p4g-pentagon", 5, 4),
            ("ih30-p31m-quadrilateral", 4, 6),
            ("ih31-p6-quadrilateral", 4, 6),
            ("ih32-p6m-quadrilateral", 4, 6),
            ("ih33-p3-quadrilateral", 4, 3),
            ("ih34-p6-quadrilateral", 4, 3),
            ("ih36-p31m-quadrilateral", 4, 3),
            ("ih37-p6m-quadrilateral", 4, 3),
            ("ih38-p31m-triangle", 3, 6),
            ("ih39-p6-triangle", 3, 6),
            ("ih40-p6m-triangle", 3, 6),
            ("ih41-p1-quadrilateral", 4, 1),
            ("ih42-pm-quadrilateral", 4, 2),
            ("ih43-pg-quadrilateral", 4, 2),
            ("ih44-pg-quadrilateral", 4, 2),
            ("ih45-cm-quadrilateral", 4, 2),
            ("ih46-p2-quadrilateral", 4, 2),
            ("ih47-p2-quadrilateral", 4, 2),
            ("ih49-pmg-quadrilateral", 4, 4),
            ("ih50-pmg-quadrilateral", 4, 4),
            ("ih51-pgg-quadrilateral", 4, 4),
            ("ih52-pgg-quadrilateral", 4, 4),
            ("ih53-pgg-quadrilateral", 4, 4),
            ("ih54-cmm-quadrilateral", 4, 4),
            ("ih55-p4-quadrilateral", 4, 4),
            ("ih56-p4g-quadrilateral", 4, 8),
            ("ih57-p2-quadrilateral", 4, 1),
            ("ih58-pmg-quadrilateral", 4, 2),
            ("ih59-pgg-quadrilateral", 4, 2),
            ("ih61-p4-quadrilateral", 4, 2),
            ("ih62-p4-quadrilateral", 4, 1),
            ("ih64-pm-quadrilateral", 4, 1),
            ("ih66-pmg-quadrilateral", 4, 2),
            ("ih67-cmm-quadrilateral", 4, 2),
            ("ih68-cm-quadrilateral", 4, 1),
            ("ih69-pmg-quadrilateral", 4, 2),
            ("ih71-p4g-quadrilateral", 4, 4),
            ("ih72-pmm-quadrilateral", 4, 1),
            ("ih73-p4g-quadrilateral", 4, 2),
            ("ih74-cmm-quadrilateral", 4, 1),
            ("ih76-p4m-quadrilateral", 4, 1),
            ("ih77-p6m-triangle", 3, 12),
            ("ih78-cmm-triangle", 3, 4),
            ("ih79-p4-triangle", 3, 4),
            ("ih81-p4g-triangle", 3, 8),
            ("ih82-p4m-triangle", 3, 4),
            ("ih83-cm-triangle", 3, 2),
            ("ih84-p2-triangle", 3, 2),
            ("ih85-pmg-triangle", 3, 4),
            ("ih86-pgg-triangle", 3, 4),
            ("ih88-p6-triangle", 3, 6),
            ("ih90-p6-triangle", 3, 2),
            ("ih91-cmm-triangle", 3, 2),
            ("ih93-p6m-triangle", 3, 2),
        ] {
            let base = ["--tiling", id, "--width", "600", "--height", "600"];
            let off = export_svg(&format!("{id}_tm_off"), &base, &[]);
            let on = export_svg(&format!("{id}_tm_on"), &base, &["--tile-marks"]);
            assert_ne!(off, on, "{id}: the marks must appear");
            assert_eq!(on.matches(open).count(), 1, "{id}: exactly one marks group");
            assert_eq!(strip_group(&on), off, "{id}: only the group may be inserted");
            let group = {
                let i = on.find(open).unwrap();
                let tail = &on[i..];
                tail[..tail.find("</g>").unwrap() + 4].to_string()
            };
            // Pass 1 fills are `" fill="rgb("` paths; the background rect
            // is the one non-path holder (same count law as Landing B).
            let tiles = off.matches(r#"" fill="rgb("#).count() - 1;
            assert!(tiles >= 8, "{id}: tiny export view ({tiles})");
            assert_eq!(
                group.matches(r#"data-mark="glyph""#).count(),
                tiles,
                "{id}: one glyph per emitted tile"
            );
            assert_eq!(
                group.matches(r#"data-mark="pair""#).count(),
                tiles * nv,
                "{id}: {nv} arrows per emitted tile"
            );
            // Aspect classes: every class of the record appears, and no
            // class outside it is ever named.
            for a in 0..na {
                assert!(
                    group.contains(&format!(r#"data-aspect="{a}""#)),
                    "{id}: aspect class {a} absent from the census"
                );
            }
            assert!(
                !group.contains(&format!(r#"data-aspect="{na}""#)),
                "{id}: aspect class {na} is outside the record"
            );
            // Both reversal classes occur on multi-aspect cards' arrows…
            // (glyph paths never carry the attribute, so only pairs count)
            let _ = group.matches(r#"data-reversed="true""#).count();
        }

        // Composes: with walls, mirror and supertile flags the group is
        // still exactly the insertion over the same composite off-render.
        let base = [
            "--tiling", "ih7-p3-hexagon", "--width", "500", "--height", "500",
            "--strapwork", "45", "--mirror", "--highlight-supertiles",
        ];
        let off = export_svg("ih7_tm_x_off", &base, &[]);
        let on = export_svg("ih7_tm_x_on", &base, &["--tile-marks"]);
        assert_eq!(strip_group(&on), off, "composite: only the group may be inserted");
        // Z-order in the export: the marks group sits after the wall pass
        // (wall stroke 0.012·min(w,h) of the world region — a width no
        // other group uses) and before the document tail.
        let idx = on.find(open).unwrap();
        let walls_idx = on
            .find(r#"stroke-linecap="round">"#)
            .expect("wall group opener");
        assert!(walls_idx < idx, "marks must paint over the walls");
    }

    #[test]
    fn tile_marks_conflicts_are_named_parse_errors() {
        // Documented as mutually exclusive with --decoration and
        // --dual-overlay; both must be named parse errors, never silent.
        let err = parse_export(&args(&[
            "--tiling", "ih1-p1-hexagon", "--dual-overlay", "--tile-marks",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--tile-marks") && err.contains("--dual-overlay"),
            "--tile-marks × --dual-overlay must name both flags, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "ih1-p1-hexagon", "--strapwork", "45", "--decoration", "fill",
            "--tile-marks",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--tile-marks") && err.contains("--decoration"),
            "--tile-marks × --decoration must name both flags, got {err:?}"
        );
    }

    #[test]
    fn prototile_insets_flag_parses_and_defaults_off() {
        let a = parse_export(&args(&["--tiling", "hat", "--prototile-insets"]))
            .expect("flag parses");
        assert!(a.prototile_insets, "the flag must set the export arg");
        let d = parse_export(&args(&["--tiling", "hat"])).expect("defaults");
        assert!(!d.prototile_insets, "the flag defaults off");
    }

    #[test]
    fn prototile_insets_conflicts_are_named_parse_errors() {
        // Documented as mutually exclusive with --decoration and
        // --dual-overlay; both must be named parse errors, never silent.
        let err = parse_export(&args(&[
            "--tiling", "hat", "--dual-overlay", "--prototile-insets",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--prototile-insets") && err.contains("--dual-overlay"),
            "--prototile-insets × --dual-overlay must name both flags, got {err:?}"
        );
        let err = parse_export(&args(&[
            "--tiling", "hat", "--strapwork", "45", "--decoration", "fill",
            "--prototile-insets",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--prototile-insets") && err.contains("--decoration"),
            "--prototile-insets × --decoration must name both flags, got {err:?}"
        );
    }

    // ── --strapwork-bands (M245, islamic-scoped strapwork mode) ──

    #[test]
    fn strapwork_bands_flag_parses_and_defaults_off() {
        let a = parse_export(&args(&[
            "--tiling", "girih-star-cross", "--strapwork", "60", "--strapwork-bands",
        ]))
        .expect("flag parses");
        assert!(a.strapwork_bands, "the flag must set the export arg");
        let d = parse_export(&args(&["--tiling", "girih-star-cross"])).expect("defaults");
        assert!(!d.strapwork_bands, "the flag defaults off");
    }

    #[test]
    fn strapwork_bands_conflicts_are_named_parse_errors() {
        // (a) × --decoration: mutually exclusive — both select a decoration
        // render of the wall map.
        let err = parse_export(&args(&[
            "--tiling", "girih-star-cross", "--strapwork", "60",
            "--decoration", "fill", "--strapwork-bands",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strapwork-bands") && err.contains("--decoration"),
            "--strapwork-bands × --decoration must name both flags, got {err:?}"
        );

        // (b) requires --strapwork DEG (the contact angle drives the wall map).
        let err = parse_export(&args(&[
            "--tiling", "girih-star-cross", "--strapwork-bands",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strapwork-bands") && err.contains("--strapwork DEG"),
            "--strapwork-bands without --strapwork must name the requirement, got {err:?}"
        );

        // (c) islamic scope: a non-islamic substrate is a named refusal.
        let err = parse_export(&args(&[
            "--tiling", "square", "--strapwork", "60", "--strapwork-bands",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strapwork-bands") && err.contains("not an islamic substrate"),
            "a non-islamic substrate must be a named refusal, got {err:?}"
        );

        // (d) composition refusals — the mode replaces the tiling render, so
        // every overlay flag that keys off it is a named refusal (mirroring
        // the --decoration exclusions), never a silent no-op.
        for flag in ["--dual-overlay", "--mirror", "--tile-marks", "--prototile-insets"] {
            let err = parse_export(&args(&[
                "--tiling", "girih-star-cross", "--strapwork", "60",
                "--strapwork-bands", flag,
            ]))
            .unwrap_err();
            assert!(
                err.contains("--strapwork-bands") && err.contains(flag),
                "{flag} × --strapwork-bands must name both flags, got {err:?}"
            );
        }
    }

    /// FNV-1a 64 (offset basis 0xcbf29ce484222325, prime 0x100000001b3).
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    // ── θ-freedom export route (--two-point-theta / --two-point-delta /
    //    --motif-offset): rendered byte gates. Classic agreement (A1),
    //    two-run determinism (A2), the absent-pair defaulting ruling, and
    //    the hankin-3-12-12 engine-encoding pin. The wrapper-level
    //    cell-equality pins live in tess-tilings' theta_search tests;
    //    these pins are the rendered bytes. ──

    /// FNV-1a-64 of the `hankin-3-12-12` classic-point export (400×300;
    /// the bare registered bake and the rebuilt-at-offset-0 render
    /// coincide byte-for-byte — one partition, two engine encodings
    /// ≤ 2 ulp apart, measured in the tess-tilings wrapper census).
    const T312_CLASSIC_FNV: u64 = 0xce5be4ad0b5052d6; // 208070 B @ 400×300

    #[test]
    fn theta_freedom_classic_agreement_bytes() {
        // A1 (square arm): the rebuilt-at-classic render (θ_e = 45°,
        // δ = 0.5) is byte-identical to the bare export — the square
        // carrier's class-0 edge is exactly 1.0, so the fraction route
        // reproduces the registration's absolute split bit-for-bit.
        let base: &[&str] = &[
            "--tiling", "hankin-square-two-point", "--width", "400", "--height", "300",
        ];
        assert_eq!(
            export_svg("tp_sq_bare", base, &[]),
            export_svg(
                "tp_sq_classic",
                base,
                &["--two-point-theta", "45", "--two-point-delta", "0.5"]
            ),
            "square two-point: rebuilt-at-classic must equal the bare export byte-for-byte"
        );
        // A1 (4.8.8 motif arm): all-zero offsets are the classic
        // assignment — byte-identical to the bare export.
        let base: &[&str] = &[
            "--tiling", "hankin-4-8-8-motifs", "--width", "400", "--height", "300",
        ];
        assert_eq!(
            export_svg("m488_bare", base, &[]),
            export_svg("m488_zero", base, &["--motif-offset", "0,0"]),
            "4-8-8 motifs: rebuilt-at-classic must equal the bare export byte-for-byte"
        );
        // A1 (hex arm): the rebuilt-at-classic render is byte-identical to
        // the bare export — measured. At the CELL level the hex carrier's
        // class-0 edge is 1.0 only to 1 ulp (0.8660254037844386² ≠ 0.75
        // exactly) while the registration bakes the ABSOLUTE split
        // DELTA = 0.5, so the fraction route (0.5·edge0 — the v2 axis's
        // own delta_frac semantics) rebuilds vertices ≤ 2 ulp off the
        // registered bake (pinned numerically, max |Δ| < 1e-15, in
        // tess-tilings' theta_search wrapper test); at the RENDER level
        // that ≤ 1e-15 delta vanishes under the SVG's 4-decimal
        // coordinate stringification for this view, so the bytes
        // coincide. If this assert ever fires, either the registration's
        // absolute-δ encoding or the renderer's coordinate precision
        // changed — re-pin both arms.
        let base: &[&str] = &[
            "--tiling", "hankin-hex-two-point", "--width", "400", "--height", "300",
        ];
        assert_eq!(
            export_svg("tp_hex_bare", base, &[]),
            export_svg(
                "tp_hex_classic",
                base,
                &["--two-point-theta", "45", "--two-point-delta", "0.5"]
            ),
            "hex two-point: rebuilt-at-classic must equal the bare export byte-for-byte (the ≤ 1-ulp cell delta vanishes at 4-decimal rendering)"
        );
        // A1 (3-12-12 arm): rebuilt-at-offset-0 goes through the MOTIF-path
        // engine while the bare export renders the registered single-point
        // bake. MEASURED (the tess-tilings wrapper census): one partition,
        // two engine encodings ≤ 2 ulp apart (21 = 21 cells, 0 seed diffs,
        // 26 vertex coordinates off by ≤ 4.45e-16) — the rendered bytes
        // coincide at the classic assignment (the ulp delta vanishes at
        // 4-decimal rendering); non-zero offsets are where the route
        // renders partitions the registered bake cannot express. The
        // routing rule stands (the registered bake is never rewritten)
        // and the byte-level pin:
        let base: &[&str] = &[
            "--tiling", "hankin-3-12-12", "--width", "400", "--height", "300",
        ];
        let bare = export_svg("t312_bare", base, &[]);
        let rebuilt = export_svg("t312_zero", base, &["--motif-offset", "0,0,0"]);
        assert_eq!(
            bare, rebuilt,
            "3-12-12: rebuilt-at-classic must equal the bare export byte-for-byte (one partition, two engine encodings ≤ 2 ulp apart)"
        );
        assert_eq!(
            fnv1a64(bare.as_bytes()),
            T312_CLASSIC_FNV,
            "3-12-12 classic-point render (both engine routes coincide)"
        );
    }

    #[test]
    fn theta_freedom_two_run_determinism_bytes() {
        // A2: every freedom flag at ≥ 2 values renders byte-identically
        // across two runs (the house determinism bar, no FNV shortcut —
        // full byte equality).
        let cases: &[(&[&str], &[&str])] = &[
            (
                &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
                &["--two-point-theta", "30"],
            ),
            (
                &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
                &["--two-point-theta", "60"],
            ),
            (
                &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
                &["--two-point-delta", "0.0"],
            ),
            (
                &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
                &["--two-point-delta", "0.25"],
            ),
            (
                &["--tiling", "hankin-hex-two-point", "--width", "400", "--height", "300"],
                &["--two-point-theta", "35", "--two-point-delta", "0.3"],
            ),
            (
                &["--tiling", "hankin-4-8-8-motifs", "--width", "400", "--height", "300"],
                &["--motif-offset", "5,-5"],
            ),
            (
                &["--tiling", "hankin-4-8-8-motifs", "--width", "400", "--height", "300"],
                &["--motif-offset", "10,-10"],
            ),
            (
                &["--tiling", "hankin-3-12-12", "--width", "400", "--height", "300"],
                &["--motif-offset", "10,-5,0"],
            ),
        ];
        for (i, (base, extra)) in cases.iter().enumerate() {
            let a = export_svg(&format!("tfr_a{i}"), base, extra);
            let b = export_svg(&format!("tfr_b{i}"), base, extra);
            assert_eq!(a, b, "case {i} ({extra:?}): two runs must be byte-identical");
        }
    }

    #[test]
    fn theta_freedom_absent_pair_member_defaults_to_classic() {
        // The defaulting ruling: an absent member of the two-point pair
        // defaults to the registered classic (θ_e = 45°, δ = 0.5 — the
        // hankin square/hex registration constants, the --scale
        // defaulting rule). The defaulting must be byte-invisible:
        // each single-flag render equals the explicit-both render (and
        // on the square carrier the both-at-classic render equals the
        // bare export — pinned in theta_freedom_classic_agreement_bytes).
        let base: &[&str] = &[
            "--tiling", "hankin-square-two-point", "--width", "400", "--height", "300",
        ];
        let both = export_svg(
            "tfd_both",
            base,
            &["--two-point-theta", "45", "--two-point-delta", "0.5"],
        );
        assert_eq!(
            export_svg("tfd_theta_only", base, &["--two-point-theta", "45"]),
            both,
            "--two-point-delta absent must default to δ = 0.5"
        );
        assert_eq!(
            export_svg("tfd_delta_only", base, &["--two-point-delta", "0.5"]),
            both,
            "--two-point-theta absent must default to θ_e = 45°"
        );
        // The same defaulting on the hex carrier. MEASURED: the rebuilt
        // cells differ from the registered bake by ≤ 2 ulp per vertex
        // (the fraction route's 0.5·edge0 vs the baked ABSOLUTE δ = 0.5;
        // edge0 = 1.0 only to 1 ulp) but the renders coincide — so the
        // single-flag, explicit-both, AND bare renders are all
        // byte-identical here (the bare equality is also pinned in
        // theta_freedom_classic_agreement_bytes).
        let base: &[&str] = &[
            "--tiling", "hankin-hex-two-point", "--width", "400", "--height", "300",
        ];
        let both = export_svg(
            "tfdh_both",
            base,
            &["--two-point-theta", "45", "--two-point-delta", "0.5"],
        );
        assert_eq!(
            export_svg("tfdh_bare", base, &[]),
            both,
            "hex: the explicit-both classic render equals the bare export byte-for-byte"
        );
        assert_eq!(
            export_svg("tfdh_theta_only", base, &["--two-point-theta", "45"]),
            both,
            "hex: --two-point-delta absent must default to δ = 0.5"
        );
        assert_eq!(
            export_svg("tfdh_delta_only", base, &["--two-point-delta", "0.5"]),
            both,
            "hex: --two-point-theta absent must default to θ_e = 45°"
        );
    }

    #[test]
    fn strapwork_bands_off_state_is_byte_identical_to_base() {
        // The flag's absence must leave every existing render byte-identical
        // to the pre-B3 base (the M205/M206/M208 off-state contract). Re-run
        // the six-battery exports (flag absent) and pin their FNV-1a 64
        // against the constants captured at base 2a50afe. The square canvas
        // (--width/--height 1200) keeps the world region 1:1 (world_w ==
        // world_h) so the re-render reproduces the pinned bytes.
        let cases: &[(&str, &[&str], u64, usize)] = &[
            (
                "01_square_plain",
                &["--tiling", "square", "--width", "1200", "--height", "1200"],
                7674428364832930590,
                83469,
            ),
            (
                "02_hexagon_walls",
                &[
                    "--tiling", "hexagon", "--strapwork", "60",
                    "--width", "1200", "--height", "1200",
                ],
                11567791402353055102,
                236765,
            ),
            (
                "sc_fill_2.0",
                &[
                    "--tiling", "girih-star-cross", "--scale", "2.0",
                    "--strapwork", "60", "--decoration", "fill",
                    "--width", "1200", "--height", "1200",
                ],
                4049923777699982871,
                26247,
            ),
            (
                "pic3636_fill_1",
                &[
                    "--tiling", "pic-3-6-3-6", "--strapwork", "60",
                    "--decoration", "fill", "--width", "1200", "--height", "1200",
                ],
                12496429496090590067,
                607532,
            ),
            (
                "hexagram_fill_1",
                &[
                    "--tiling", "hexagram", "--strapwork", "60",
                    "--decoration", "fill", "--width", "1200", "--height", "1200",
                ],
                17911483284637531624,
                1845369,
            ),
            (
                "sc_interlace_2",
                &[
                    "--tiling", "girih-star-cross", "--scale", "2.0",
                    "--strapwork", "60", "--decoration", "interlace",
                    "--width", "1200", "--height", "1200",
                ],
                7103177644315813102,
                4130604,
            ),
        ];
        for (tag, base, want_hash, want_len) in cases {
            let svg = export_svg(tag, base, &[]);
            assert_eq!(
                svg.len(),
                *want_len,
                "{tag}: off-state byte length {} != pinned {want_len}",
                svg.len()
            );
            let got = fnv1a64(svg.as_bytes());
            assert_eq!(
                got,
                *want_hash,
                "{tag}: off-state FNV-1a 64 {got} != pinned {want_hash} \
                 (flag absence must be byte-identical to base)"
            );
        }
    }

    #[test]
    fn strapwork_bands_on_state_three_tone_and_honest_never_clean_failure() {
        // On an ever-clean islamic card the 3-tone face paint is visible:
        // face0 → star (DECOR_FACE_A lapis rgb(42,82,132)), face1 → petal
        // (DECOR_BAND ochre rgb(198,138,61)). The two-tone bone
        // (DECOR_FACE_B rgb(226,213,186)) must NOT appear as a face fill.
        let svg = export_svg(
            "sc_bands_on",
            &[
                "--tiling", "girih-star-cross", "--scale", "2.0",
                "--strapwork", "60", "--strapwork-bands",
                "--width", "1200", "--height", "1200",
            ],
            &[],
        );
        let (mut star, mut petal, mut bone) = (0usize, 0usize, 0usize);
        for chunk in svg.split("<path ") {
            let Some(chunk) = chunk.strip_prefix(r#"data-deco="face"#) else {
                continue;
            };
            let cls: u32 = chunk
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap();
            let fill = chunk
                .split(r#"fill="rgb("#)
                .nth(1)
                .expect("face path carries a fill")
                .split(')')
                .next()
                .unwrap();
            match (cls, fill) {
                (0, "42,82,132") => star += 1,
                (1, "198,138,61") => petal += 1,
                (_, f) if f == "226,213,186" => bone += 1,
                (c, f) => panic!("unexpected face paint: class {c} → fill {f}"),
            }
        }
        assert!(star > 0, "no star (face0/lapis) faces rendered");
        assert!(petal > 0, "no petal (face1/ochre) faces rendered");
        assert_eq!(bone, 0, "the two-tone bone face fill must not appear under ThreeTone");

        // The never-clean card (girih-shesh-band is never-clean at every δ,
        // F2 TABLE §2) must surface the honest DecorationError — no SVG,
        // the export fails — never a silent 2-tone fallback.
        let path =
            std::env::temp_dir().join(format!("tess_tui_bands_never_{}.svg", std::process::id()));
        let mut argv: Vec<String> = [
            "--tiling", "girih-shesh-band", "--scale", "2.0",
            "--strapwork", "60", "--strapwork-bands",
            "--width", "1200", "--height", "1200",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.push("--out".to_string());
        argv.push(path.to_string_lossy().to_string());
        let r = super::export(&argv);
        assert!(
            r.is_err(),
            "the never-clean card must fail honestly, not emit a 2-tone fallback: {r:?}"
        );
        let _ = std::fs::remove_file(&path);
        assert!(!path.exists(), "no SVG must be written on the never-clean path");
    }

    // ── --palette (role→color taxonomy of the strapwork-bands render) ──

    #[test]
    fn palette_flag_parses_and_defaults_classic() {
        let a = parse_export(&args(&[
            "--tiling", "girih-star-cross", "--strapwork", "60",
            "--strapwork-bands", "--palette", "invert",
        ]))
        .expect("--palette invert parses on its carrier");
        assert_eq!(a.palette, tess_core::svg::Palette::Invert);
        for mode in tess_core::svg::PALETTE_MODES {
            let a = parse_export(&args(&[
                "--tiling", "girih-star-cross", "--strapwork", "60",
                "--strapwork-bands", "--palette", mode,
            ]))
            .unwrap_or_else(|e| panic!("--palette {mode} must parse on the carrier: {e}"));
            assert_eq!(a.palette.name(), *mode, "the parsed mode round-trips its name");
        }
        let d = parse_export(&args(&["--tiling", "girih-star-cross"])).expect("defaults");
        assert_eq!(d.palette, tess_core::svg::Palette::Classic, "flag absent == classic");
    }

    #[test]
    fn palette_unknown_mode_is_a_named_parse_error() {
        // One refusal text, pinned verbatim (house style: the value is
        // named and the valid set is parenthesized — the M247
        // carrier-refusal pattern).
        let err = parse_export(&args(&[
            "--tiling", "girih-star-cross", "--strapwork", "60",
            "--strapwork-bands", "--palette", "bogus",
        ]))
        .unwrap_err();
        assert_eq!(
            err,
            "bad --palette 'bogus': unknown mode (expected classic | invert | mono-ochre)",
            "unknown --palette modes must refuse with this one text"
        );
        // Banked (night) and rejected (mono-lapis, bone-bg) exp-palette
        // rows stay refused by name — nothing was landed for them.
        for banked in ["night", "mono-lapis", "bone-bg"] {
            let err = parse_export(&args(&[
                "--tiling", "girih-star-cross", "--strapwork", "60",
                "--strapwork-bands", "--palette", banked,
            ]))
            .unwrap_err();
            assert!(
                err.starts_with(&format!("bad --palette '{banked}'"))
                    && err.ends_with("(expected classic | invert | mono-ochre)"),
                "{banked} must be refused by name, got {err:?}"
            );
        }
        // The refusal is honest: the export fails and no SVG is written.
        let path = std::env::temp_dir()
            .join(format!("tess_tui_palette_refuse_{}.svg", std::process::id()));
        let mut argv: Vec<String> = [
            "--tiling", "girih-star-cross", "--strapwork", "60",
            "--strapwork-bands", "--palette", "bogus",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.push("--out".to_string());
        argv.push(path.to_string_lossy().to_string());
        assert!(super::export(&argv).is_err(), "an unknown mode must fail the export");
        assert!(!path.exists(), "no SVG may be written on the refusal path");
    }

    #[test]
    fn palette_modes_require_the_strapwork_bands_carrier() {
        // A mode without its carrier is a named refusal, never a silent
        // no-op on a two-tone render — the flag cannot reach TwoTone at
        // all (containment by surface, pinned here and at the core level).
        for mode in ["invert", "mono-ochre"] {
            let err = parse_export(&args(&[
                "--tiling", "girih-star-cross", "--strapwork", "60", "--palette", mode,
            ]))
            .unwrap_err();
            assert!(
                err.contains(&format!("--palette {mode}"))
                    && err.contains("--strapwork-bands")
                    && err.contains("requires"),
                "--palette {mode} without --strapwork-bands must name both flags, got {err:?}"
            );
        }
        // classic is the shipped rule everywhere, so it needs no carrier.
        parse_export(&args(&["--tiling", "square", "--palette", "classic"]))
            .expect("--palette classic parses without the carrier");
    }

    #[test]
    fn palette_mode_pins_and_two_tone_containment() {
        // Mode pins on the c2 band capture (girih-star-cross, scale 2.0,
        // δ 60, 1200×1200): the exp-palette sweep values re-derived at
        // this tip, now pinned in-tree.
        let base = [
            "--tiling", "girih-star-cross", "--scale", "2.0",
            "--strapwork", "60", "--strapwork-bands",
            "--width", "1200", "--height", "1200",
        ];
        let classic = export_svg("palette_c2_absent", &base, &[]);
        assert_eq!(
            fnv1a64(classic.as_bytes()),
            8993544615697567559,
            "flag absence stays on the shipped M245 capture"
        );
        let classic_x = export_svg("palette_c2_classic", &base, &["--palette", "classic"]);
        assert_eq!(classic_x, classic, "--palette classic == flag absent, byte-for-byte");
        let invert = export_svg("palette_c2_invert", &base, &["--palette", "invert"]);
        assert_eq!(invert.len(), 26132, "invert byte length");
        assert_eq!(
            fnv1a64(invert.as_bytes()),
            3859992616953240779,
            "invert mode pin (exp-palette c2 row)"
        );
        let mono = export_svg("palette_c2_mono_ochre", &base, &["--palette", "mono-ochre"]);
        assert_eq!(mono.len(), 26247, "mono-ochre byte length");
        assert_eq!(
            fnv1a64(mono.as_bytes()),
            18094292062645333708,
            "mono-ochre mode pin (exp-palette c2 row)"
        );

        // Role census: invert is the exact arm-pair swap of classic (face0
        // lapis↔face1 ochre at identical per-class counts — both classes
        // are live in the band cell, the defensive background arm stays
        // dead); mono-ochre collapses both roles onto the band ochre; the
        // two-tone bone appears in no mode.
        let census = |svg: &str| -> (usize, usize, usize, usize) {
            let (mut f0_l, mut f0_o, mut f1_l, mut f1_o) = (0usize, 0usize, 0usize, 0usize);
            for chunk in svg.split("<path ") {
                let Some(chunk) = chunk.strip_prefix(r#"data-deco="face"#) else {
                    continue;
                };
                let cls: u32 = chunk
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .unwrap();
                let fill = chunk
                    .split(r#"fill="rgb("#)
                    .nth(1)
                    .expect("face path carries a fill")
                    .split(')')
                    .next()
                    .unwrap();
                match (cls, fill) {
                    (0, "42,82,132") => f0_l += 1,
                    (0, "198,138,61") => f0_o += 1,
                    (1, "42,82,132") => f1_l += 1,
                    (1, "198,138,61") => f1_o += 1,
                    (_, "226,213,186") => {
                        panic!("two-tone bone must never paint a face under a palette mode")
                    }
                    (c, f) => panic!("unexpected face paint: class {c} → fill {f}"),
                }
            }
            (f0_l, f0_o, f1_l, f1_o)
        };
        let (c0l, c0o, c1l, c1o) = census(&classic);
        assert!(
            c0l > 0 && c1o > 0 && c0o == 0 && c1l == 0,
            "classic = lapis on face0, ochre on face1, got ({c0l}, {c0o}, {c1l}, {c1o})"
        );
        let (i0l, i0o, i1l, i1o) = census(&invert);
        assert_eq!(
            (i0l, i0o, i1l, i1o),
            (c0o, c0l, c1o, c1l),
            "invert = the exact arm-pair swap at unchanged per-class counts"
        );
        assert!(i0o > 0 && i1l > 0, "both swapped roles are live");
        let (m0l, m0o, m1l, m1o) = census(&mono);
        assert_eq!((m0l, m1l), (0, 0), "mono-ochre paints no lapis face");
        assert_eq!((m0o, m1o), (c0l, c1o), "mono-ochre = every face ochre, counts unchanged");

        // Containment: the two-tone captures never see the taxonomy — the
        // modes are refused without the carrier (pinned above), and the
        // only palette value a TwoTone render accepts, classic, leaves the
        // M247 honeycomb (c1) and the M245 decoration-fill (c5) captures
        // byte-identical to their banked pins.
        let c1 = export_svg(
            "palette_c1_classic",
            &[
                "--tiling", "dodecagon-hexagram-honeycomb", "--medallion-weave",
                "--strapwork", "60", "--decoration", "outline",
            ],
            &["--palette", "classic"],
        );
        assert_eq!(c1.len(), 8002248, "c1 byte length");
        assert_eq!(
            fnv1a64(c1.as_bytes()),
            2331480880661924968,
            "--palette classic leaves the M247 honeycomb capture byte-identical"
        );
        let c5 = export_svg(
            "palette_c5_classic",
            &[
                "--tiling", "girih-star-cross", "--scale", "2.0",
                "--strapwork", "60", "--decoration", "fill",
                "--width", "1200", "--height", "1200",
            ],
            &["--palette", "classic"],
        );
        assert_eq!(c5.len(), 26247, "c5 byte length");
        assert_eq!(
            fnv1a64(c5.as_bytes()),
            4049923777699982871,
            "--palette classic leaves the M245 TwoTone fill capture byte-identical"
        );
    }

    /// The phase-1 off-state contract: with `--interstitial-weave`
    /// ABSENT, the honeycomb card's `--medallion-weave --decoration
    /// outline` exports must be byte-identical to the pre-phase-1 base
    /// (constants captured with the base binary at 3dcd61d, default
    /// 1200×800 canvas). Three δs pin the full wall-map → gate → render
    /// path; flag absence must never perturb a byte.
    #[test]
    fn interstitial_off_state_is_byte_identical_to_base() {
        let cases: &[(&str, &[&str], u64, usize)] = &[
            (
                "hhw_weave_30",
                &[
                    "--tiling", "dodecagon-hexagram-honeycomb",
                    "--medallion-weave", "--strapwork", "30", "--decoration", "outline",
                ],
                7885631534529243108,
                8138536,
            ),
            (
                "hhw_weave_60",
                &[
                    "--tiling", "dodecagon-hexagram-honeycomb",
                    "--medallion-weave", "--strapwork", "60", "--decoration", "outline",
                ],
                2331480880661924968,
                8002248,
            ),
            (
                "hhw_weave_90",
                &[
                    "--tiling", "dodecagon-hexagram-honeycomb",
                    "--medallion-weave", "--strapwork", "90", "--decoration", "outline",
                ],
                15141067477968101874,
                6133388,
            ),
        ];
        for (tag, base, want_hash, want_len) in cases {
            let svg = export_svg(tag, base, &[]);
            assert_eq!(
                svg.len(),
                *want_len,
                "{tag}: off-state byte length {} != pinned {want_len}",
                svg.len()
            );
            let got = fnv1a64(svg.as_bytes());
            assert_eq!(
                got,
                *want_hash,
                "{tag}: off-state FNV-1a 64 {got} != pinned {want_hash} \
                 (flag absence must be byte-identical to base)"
            );
        }
    }

    /// The off-state gate errors are byte-stable too: the two decoration
    /// failures the base produces for this card at δ=45 (interlace: open
    /// wall ends with the medallion-witness clause; fill: odd-degree
    /// vertices) carry verbatim the base-captured messages — flag
    /// absence must not perturb a single character of the engine's named
    /// errors either. No SVG is written on the failure path.
    #[test]
    fn interstitial_off_state_error_strings_match_base() {
        let path =
            std::env::temp_dir().join(format!("tess_tui_hhw_offerr_{}.svg", std::process::id()));
        let mk = |style: &str| -> Vec<String> {
            let mut v: Vec<String> = [
                "--tiling", "dodecagon-hexagram-honeycomb", "--medallion-weave",
                "--strapwork", "45", "--decoration", style, "--out",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect();
            v.push(path.to_string_lossy().to_string());
            v
        };
        let interlace_err = super::export(&mk("interlace")).unwrap_err();
        assert_eq!(
            interlace_err,
            "decoration 'interlace' precondition failed: 6690 open wall end(s) inside the \
             view (degree-1 exits or ray end-caps, e.g. at (-14.836, -7.969)) — strands do \
             not close into a weave at this angle; generic contact angles give open strands, \
             a classic angle (e.g. 45° on squares, 60° on hexagonal hosts) is required — the \
             witness lies on the medallion layer 'M172 {12/4} dodecagon ⊕ {6/2} hexagram' \
             (declared absorption LandingIdentity): the weave at this contact angle does not \
             absorb the record (law (L) requires theta_record = delta)"
        );
        assert!(!path.exists(), "no SVG must be written on the interlace failure path");

        let fill_err = super::export(&mk("fill")).unwrap_err();
        assert_eq!(
            fill_err,
            "decoration 'fill' precondition failed: the wall map has 16508 odd-degree \
             vertex/vertices inside the view (e.g. at (-14.895, -9.250)) — fill needs an \
             Eulerian map (2- and 4-valent vertices only, Kaplan §3.7.1); generic contact \
             angles open the strands, try a classic angle"
        );
        assert!(!path.exists(), "no SVG must be written on the fill failure path");
        let _ = std::fs::remove_file(&path);
    }

    // ---- islamic expansion, phase 2: the C2 construction render ----------

    /// The phase-2 golden construction render pin (ASPECT-SCOPED —
    /// exp-viewport F1: size-invariance below aspect; pins at other
    /// aspects are distinct renders, not equivalents): honeycomb,
    /// `--strapwork 60 --construction-lines --decoration outline` at
    /// the default 1200×800 (3:2) canvas, default class set {0°,60°,120°}.
    /// 29,935 bytes / FNV-1a-64 6414171356983943727 (160 `data-deco="side"`
    /// paths = the 80 strands' side rails over the charcoal paper).
    ///
    /// The map is δ-free (the USAGE-documented law): the same render at
    /// four other `--strapwork` angles is byte-identical — DEG is the
    /// family gate only, never a hidden no-op. And the class set does
    /// real work: the explicit default spelling is byte-identical to the
    /// implicit one, while two non-default sets produce distinct renders.
    #[test]
    fn construction_golden_render_pin_and_delta_free_law() {
        let base: &[&str] = &[
            "--tiling", "dodecagon-hexagram-honeycomb",
            "--construction-lines", "--decoration", "outline",
        ];
        let golden = export_svg("constr_golden_60", base, &["--strapwork", "60"]);
        assert_eq!(golden.len(), 29935, "golden construction byte length");
        assert_eq!(
            fnv1a64(golden.as_bytes()),
            6414171356983943727,
            "golden construction FNV-1a 64 @1200x800 (aspect-scoped pin)"
        );
        // δ-free: five contact angles, one render.
        for delta in ["30", "45", "90", "137.5"] {
            let svg = export_svg(
                &format!("constr_golden_{delta}"),
                base,
                &["--strapwork", delta],
            );
            assert_eq!(
                svg, golden,
                "--strapwork {delta} must render the construction map byte-identically (δ-free law)"
            );
        }
        // The class set does real work: explicit default == implicit
        // default; non-default sets differ.
        let explicit = export_svg(
            "constr_golden_explicit",
            base,
            &["--strapwork", "60", "--construction-classes", "0,60,120"],
        );
        assert_eq!(explicit, golden, "explicit default class set == implicit");
        let alt = export_svg(
            "constr_golden_15_105",
            base,
            &["--strapwork", "60", "--construction-classes", "15,105"],
        );
        assert_ne!(alt, golden, "a non-default class set must change the render");
        let seven = export_svg(
            "constr_golden_seven",
            base,
            &["--strapwork", "60", "--construction-classes", "0,15,30,60,75,120,150"],
        );
        assert_ne!(seven, alt, "a second non-default set is its own render");
    }

    /// The render-time refusal texts are verbatim: a non-carrier card is
    /// the exact named refusal (the pinned carrier text from the phase-2
    /// brief), and no SVG is written. The parse-side refusals are pinned
    /// in `usage_construction_gates_match_doc` and the core unit tests.
    #[test]
    fn construction_carrier_refusal_is_verbatim() {
        let path =
            std::env::temp_dir().join(format!("tess_tui_constr_ref_{}.svg", std::process::id()));
        let mut argv: Vec<String> = [
            "--tiling", "square", "--strapwork", "60", "--construction-lines",
            "--decoration", "outline", "--out",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.push(path.to_string_lossy().to_string());
        let err = super::export(&argv).unwrap_err();
        assert_eq!(
            err,
            "--construction-lines is not carried by tiling 'square' \
             (carriers: dodecagon-hexagram-honeycomb)",
            "the carrier refusal must be verbatim (brief-pinned text)"
        );
        assert!(!path.exists(), "no SVG on the carrier refusal path");
        let _ = std::fs::remove_file(&path);
    }

    /// The all-empty class-set refusal is verbatim: a set whose every
    /// class is off the carrier's arrangement (classes 2/6/10 — 30°/90°/150°,
    /// no canonical line on the honeycomb chord layer) refuses at the
    /// render-time gate with the named error — never a blank SVG with
    /// exit 0. The mixed set stays byte-identical to the render of the
    /// on-arrangement subset (off-arrangement classes are harmless
    /// filters, never a refusal).
    #[test]
    fn construction_all_off_arrangement_set_is_a_named_refusal() {
        let base: &[&str] = &[
            "--tiling", "dodecagon-hexagram-honeycomb",
            "--strapwork", "60", "--construction-lines",
            "--decoration", "outline", "--width", "1200", "--height", "800",
        ];
        // Representative triple: the full off-arrangement set.
        let path =
            std::env::temp_dir().join(format!("tess_tui_constr_empty_{}.svg", std::process::id()));
        let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv.extend(["--construction-classes".to_string(), "30,90,150".to_string()]);
        argv.push("--out".to_string());
        argv.push(path.to_string_lossy().to_string());
        let err = super::export(&argv).unwrap_err();
        assert_eq!(
            err,
            "--construction-lines resolves to zero canonical lines on tiling 'dodecagon-hexagram-honeycomb': the class set is entirely off the carrier's arrangement (empty classes: 30°, 90° and 150°; the carrier's effective alphabet is 0°, 15°, 45°, 60°, 75°, 105°, 120°, 135° and 165°; add a class the carrier actually draws)",
            "the all-empty refusal must be verbatim"
        );
        assert!(!path.exists(), "no SVG on the all-empty refusal path");
        let _ = std::fs::remove_file(&path);
        // Representative single: one off-arrangement class.
        let path =
            std::env::temp_dir().join(format!("tess_tui_constr_empty_single_{}.svg", std::process::id()));
        let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv.extend(["--construction-classes".to_string(), "30".to_string()]);
        argv.push("--out".to_string());
        argv.push(path.to_string_lossy().to_string());
        let err = super::export(&argv).unwrap_err();
        assert_eq!(
            err,
            "--construction-lines resolves to zero canonical lines on tiling 'dodecagon-hexagram-honeycomb': the class set is entirely off the carrier's arrangement (empty classes: 30°; the carrier's effective alphabet is 0°, 15°, 45°, 60°, 75°, 105°, 120°, 135° and 165°; add a class the carrier actually draws)",
            "the single-empty refusal must be verbatim"
        );
        assert!(!path.exists(), "no SVG on the single-empty refusal path");
        let _ = std::fs::remove_file(&path);
    }

    /// A mixed set keeps rendering byte-identically to the render of
    /// its on-arrangement subset: {0,30,60,90} (an off-arrangement
    /// class 30° mixed with the 0°/60° axis grid) is byte-identical to
    /// {0,60} — off-arrangement classes are harmless filters, never a
    /// refusal (the census's off-arrangement rows).
    #[test]
    fn construction_mixed_set_renders_byte_identical_to_on_arrangement_subset() {
        let base: &[&str] = &[
            "--tiling", "dodecagon-hexagram-honeycomb",
            "--strapwork", "60", "--construction-lines",
            "--decoration", "outline", "--width", "1200", "--height", "800",
        ];
        let svg_mixed = export_svg(
            "constr_mixed_set",
            base,
            &["--construction-classes", "0,30,60,90"],
        );
        let svg_subset = export_svg(
            "constr_mixed_subset",
            base,
            &["--construction-classes", "0,60"],
        );
        assert_eq!(
            svg_mixed, svg_subset,
            "a mixed set must render exactly as its on-arrangement subset does"
        );
        assert_eq!(svg_mixed.len(), 37167, "mixed-set pin byte length");
        assert_eq!(
            fnv1a64(svg_mixed.as_bytes()),
            3536220685507067519,
            "mixed-set pin FNV-1a 64"
        );
    }

    #[test]
    fn aperiodic_toggles_compose_with_mirror_and_supertiles() {
        // --large-tile-outline keys on the family tag, so it is a byte
        // no-op even under --mirror on an untagged card, and --highlight-
        // supertiles bytes are untouched by either new pass.
        let chair: &[&str] = &["--tiling", "chair", "--width", "400", "--height", "400"];
        let off = export_svg("ch_off", chair, &["--highlight-supertiles", "--mirror"]);
        let on = export_svg(
            "ch_on",
            chair,
            &["--highlight-supertiles", "--mirror", "--large-tile-outline"],
        );
        assert_eq!(off, on, "untagged chair: the outline flag is a byte no-op even mirrored");

        // Landing A law, pinned through the export: --mirror FLIPS
        // `reflected` on every tile, so the mirrored chair is ALL reflected
        // and --highlight-reflected lightens every tile fill (background
        // rect included in positions but never painted through the ramp, so
        // exactly the tile fills move).
        let cm_off = export_svg("chm_off", chair, &["--mirror"]);
        let cm_on = export_svg("chm_on", chair, &["--mirror", "--highlight-reflected"]);
        let (fo, fn_) = (svg_fills(&cm_off), svg_fills(&cm_on));
        assert_eq!(fo.len(), fn_.len(), "only fill VALUES may change");
        let mut changed = 0;
        for (a, b) in fo.iter().zip(&fn_) {
            if a != b {
                changed += 1;
                assert_eq!(*b, spec_lighten(*a), "changed fill {a:?} → {b:?} is not the blend");
            }
        }
        assert!(changed >= 2, "mirrored chair: every tile is reflected and lightened");

        // Hat + mirror: the plain and mirrored highlighted exports differ
        // (a different set of hats is reflected) while each stays a pure
        // fill-level change of its unhighlighted twin.
        let hat: &[&str] = &["--tiling", "hat", "--width", "500", "--height", "500"];
        let pm = export_svg("hat_mh_off", hat, &["--mirror"]);
        let pm_on = export_svg("hat_mh_on", hat, &["--mirror", "--highlight-reflected"]);
        assert_ne!(pm, pm_on, "the mirrored hat view must highlight the mirrored hats");
    }

    #[test]
    fn symmetry_overlay_flag_parses_and_excludes_decoration() {
        let a =
            parse_export(&args(&["--tiling", "square", "--symmetry-overlay"])).expect("flag parses");
        assert!(a.symmetry_overlay, "the flag must set the export arg");
        let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
        assert!(!d.symmetry_overlay, "the flag defaults off");
        // Mutually exclusive with --decoration: a named parse error, not a
        // silent no-op.
        let e = parse_export(&args(&[
            "--tiling",
            "square",
            "--strapwork",
            "45",
            "--decoration",
            "fill",
            "--symmetry-overlay",
        ]))
        .unwrap_err();
        assert!(e.contains("--symmetry-overlay"), "{e}");
        assert!(e.contains("--decoration"), "the error must name the collision: {e}");
    }

    #[test]
    fn symmetry_overlay_export_noop_and_on() {
        // End-to-end through the export path: the flag is a byte-for-byte
        // no-op on aperiodic tilings (no period lattice → no overlay); on a
        // periodic tiling it appends the overlay group — cell-only for p1,
        // with rotation centers and mirrors for p6m.
        let tmp = |tag: &str| {
            std::env::temp_dir().join(format!("tess_tui_sym_{tag}_{}.svg", std::process::id()))
        };
        let export_to = |base: &[&str], overlay: bool, tag: &str| {
            let mut v: Vec<String> = base.iter().map(|s| s.to_string()).collect();
            if overlay {
                v.push("--symmetry-overlay".to_string());
            }
            v.extend(["--out".to_string(), tmp(tag).to_string_lossy().to_string()]);
            super::export(&v).unwrap();
            std::fs::read_to_string(tmp(tag)).expect("SVG readable")
        };
        let tail = "</g></svg>";

        // p1 (stepped-hexominoes): periodic, but the group carries no
        // rotation/mirror/glide operations → the overlay is the unit cell
        // alone. on == off with the overlay block stripped.
        let p1: &[&str] = &["--tiling", "stepped-hexominoes", "--width", "480", "--height", "480"];
        let off = export_to(p1, false, "p1_off");
        let on = export_to(p1, true, "p1_on");
        assert!(
            on.contains(r#"<g data-symmetry-overlay="true""#),
            "p1 on-state must carry the overlay group: {on}"
        );
        assert_eq!(on.matches(r#"data-sym="cell""#).count(), 1, "p1 overlay is cell-only: {on}");
        for sym in ["rot-2", "rot-3", "rot-4", "rot-6", "mirror", "glide"] {
            assert!(
                !on.contains(&format!(r#"data-sym="{sym}""#)),
                "p1 must have no {sym} sites: {on}"
            );
        }
        let idx = on.find(r#"<g data-symmetry-overlay="true""#).unwrap();
        assert_eq!(&on[..idx], &off[..off.len() - tail.len()], "p1: on minus overlay == off");

        // p6m (hexagon): periodic, carries 6-fold centers and mirror lines.
        let hex: &[&str] = &["--tiling", "hexagon", "--width", "480", "--height", "480"];
        let on_h = export_to(hex, true, "hex_on");
        assert!(on_h.contains(r#"data-sym="cell""#), "hex on-state must carry a cell: {on_h}");
        assert!(
            on_h.matches(r#"data-sym="rot-6""#).count() >= 1,
            "hex on-state must carry 6-fold centers: {on_h}"
        );
        assert!(
            on_h.matches(r#"data-sym="mirror""#).count() >= 1,
            "hex on-state must carry mirror lines: {on_h}"
        );
        assert!(!on_h.contains(r#"data-sym="glide""#), "p6m has no glides: {on_h}");

        // aperiodic (penrose-p1): no period lattice → the flag is a
        // byte-for-byte no-op (no overlay at all).
        let pen: &[&str] = &["--tiling", "penrose-p1", "--width", "480", "--height", "480"];
        let pen_off = export_to(pen, false, "pen_off");
        let pen_on = export_to(pen, true, "pen_on");
        assert_eq!(
            pen_on, pen_off,
            "aperiodic tiling: the overlay flag must be a byte-for-byte no-op"
        );
        assert!(!pen_on.contains("data-symmetry-overlay"), "aperiodic export must carry no overlay group");

        for tag in ["p1_off", "p1_on", "hex_on", "pen_off", "pen_on"] {
            let _ = std::fs::remove_file(tmp(tag));
        }
    }

    // ──────────────────────────────────────────────────────────────────
    // Vertex-figure-class orbit dots (C1): --vertex-orbits parse policy +
    // end-to-end evidence on a 2-uniform card.
    // ──────────────────────────────────────────────────────────────────

    #[test]
    fn vertex_orbits_flag_parses_and_excludes_decoration_and_dual() {
        let a =
            parse_export(&args(&["--tiling", "square", "--vertex-orbits"])).expect("flag parses");
        assert!(a.vertex_orbits, "the flag must set the export arg");
        let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
        assert!(!d.vertex_orbits, "the flag defaults off");
        // Mutually exclusive with --decoration: a named parse error, not a
        // silent no-op.
        let e = parse_export(&args(&[
            "--tiling",
            "square",
            "--strapwork",
            "45",
            "--decoration",
            "fill",
            "--vertex-orbits",
        ]))
        .unwrap_err();
        assert!(e.contains("--vertex-orbits"), "{e}");
        assert!(e.contains("--decoration"), "the error must name the collision: {e}");
        // Mutually exclusive with --dual-overlay: the dual frame's vertices
        // are the primal's face centers, so the primal's orbit dots would
        // not track the dual's geometry.
        let e = parse_export(&args(&[
            "--tiling", "kuniform-p6m", "--dual-overlay", "--vertex-orbits",
        ]))
        .unwrap_err();
        assert!(e.contains("--vertex-orbits"), "{e}");
        assert!(e.contains("--dual-overlay"), "the error must name the collision: {e}");
        // It composes with --mirror / --highlight-supertiles / --symmetry-overlay.
        for compose in [
            "--mirror",
            "--highlight-supertiles",
            "--symmetry-overlay",
        ] {
            parse_export(&args(&["--tiling", "kuniform-p6m", compose, "--vertex-orbits"]))
                .unwrap_or_else(|e| panic!("--vertex-orbits must compose with {compose}: {e}"));
        }
    }

    #[test]
    fn vertex_orbits_export_noop_and_on() {
        // End-to-end through the export path: the flag is a byte-for-byte
        // no-op when the complete vertices do not split into a vertex orbit
        // (the square grid's four corners form ONE class 4.4.4.4 — the
        // flag's documented "two classes" claim does not fire, but the
        // flag still emits the dots; the no-op guarantee is the OFF state,
        // which is byte-identical to the plain C5 export — pinned by
        // usage_export_flag_set_matches_code + the tess-core off pin).
        // On a 2-uniform card the on-state appends the orbit group —
        // exactly one, with two inner figure groups carrying two distinct
        // accent fills and a dot per complete vertex.
        let tmp = |tag: &str| {
            std::env::temp_dir().join(format!("tess_tui_vo_{tag}_{}.svg", std::process::id()))
        };
        let export_to = |base: &[&str], orbits: bool, tag: &str| {
            let mut v: Vec<String> = base.iter().map(|s| s.to_string()).collect();
            if orbits {
                v.push("--vertex-orbits".to_string());
            }
            v.extend(["--out".to_string(), tmp(tag).to_string_lossy().to_string()]);
            super::export(&v).unwrap();
            std::fs::read_to_string(tmp(tag)).expect("SVG readable")
        };
        let tail = "</g></svg>";

        // 2-uniform card (kuniform-p6m, vertex_config "(3⁶; 3².6²)"): the
        // on-state must carry exactly one orbit group, with two inner
        // figure groups and a non-empty circle count.
        let card: &[&str] = &["--tiling", "kuniform-p6m", "--width", "480", "--height", "480"];
        let off = export_to(card, false, "p6m_off");
        let on = export_to(card, true, "p6m_on");
        assert!(
            !off.contains(r#"<g data-vertex-orbits="true""#),
            "off-state must carry no orbit group"
        );
        assert!(
            on.contains(r#"<g data-vertex-orbits="true""#),
            "on-state must carry the orbit group: {on}"
        );
        assert_eq!(
            on.matches(r#"<g data-vertex-orbits="true""#).count(), 1,
            "exactly one orbit group: {on}"
        );
        assert_eq!(
            on.matches(r#"<g data-orbit-figure="true""#).count(), 0,
            "figure groups carry the figure, not the marker: {on}"
        );
        let figs = on.matches(r#"<g data-orbit-figure=""#).count();
        assert_eq!(figs, 2, "exactly two inner figure groups: {on}");
        assert!(
            on.matches("<circle ").count() >= 2,
            "two non-empty orbit classes → at least two dots: {on}"
        );
        // The two accent fills appear (one per figure group).
        let (ar, ag, ab) = tess_core::paint::rgb(tess_core::svg::ORBIT_A);
        let (br, bg, bb) = tess_core::paint::rgb(tess_core::svg::ORBIT_B);
        assert!(
            on.contains(&format!("fill=\"rgb({},{},{})\"", ar, ag, ab)),
            "ORBIT_A fill must appear: {on}"
        );
        assert!(
            on.contains(&format!("fill=\"rgb({},{},{})\"", br, bg, bb)),
            "ORBIT_B fill must appear: {on}"
        );
        // on == off with the orbit group stripped (the rest of the document
        // is untouched).
        let idx = on.find(r#"<g data-vertex-orbits="true""#).unwrap();
        assert!(
            on.ends_with(tail),
            "on-state must end with the closing tags: {on}"
        );
        assert_eq!(
            &on[..idx],
            &off[..off.len() - tail.len()],
            "on minus the orbit group == off"
        );

        // Aperiodic (penrose-p1): the flag is a geometry-only operation —
        // it derives the dots purely from the emitted tiles, so the on-state
        // carries the orbit group even without a period lattice (unlike
        // --symmetry-overlay, which is a no-op on aperiodic tilings).
        let pen: &[&str] = &["--tiling", "penrose-p1", "--width", "480", "--height", "480"];
        let pen_off = export_to(pen, false, "pen_off");
        let pen_on = export_to(pen, true, "pen_on");
        assert!(!pen_off.contains(r#"<g data-vertex-orbits="true""#));
        // The flag still works on aperiodic tilings — it is a pure geometry
        // derivation, not a symmetry one. The aperiodic tiling is
        // 1-uniform so the dot count equals the single-class count.
        assert!(
            pen_on.contains(r#"<g data-vertex-orbits="true""#),
            "aperiodic on-state must still carry the orbit group: {pen_on}"
        );

        for tag in ["p6m_off", "p6m_on", "pen_off", "pen_on"] {
            let _ = std::fs::remove_file(tmp(tag));
        }
    }

    #[test]
    fn decoration_errors_are_honest_and_pre_generation() {
        let e = parse_export(&args(&["--tiling", "square", "--decoration", "weave"])).unwrap_err();
        assert!(e.contains("bad --decoration"), "{e}");
        assert!(e.contains("fill | outline | interlace | outline-interlace"), "{e}");
        let e = parse_export(&args(&["--tiling", "square", "--decoration", "fill"])).unwrap_err();
        assert!(e.contains("--decoration requires --strapwork"), "{e}");
        let e = parse_export(&args(&[
            "--tiling",
            "square",
            "--strapwork",
            "45",
            "--decoration",
            "fill",
            "--band-w",
            "0",
        ]))
        .unwrap_err();
        assert!(e.contains("--band-w"), "{e}");
        let e = parse_export(&args(&[
            "--tiling",
            "square",
            "--strapwork",
            "45",
            "--decoration",
            "fill",
            "--band-w",
            "nan",
        ]))
        .unwrap_err();
        assert!(e.contains("--band-w"), "{e}");
        // All of these fire inside parse_export — before any registry or
        // filesystem access (unknown tiling `square` never reached).
    }
    // ──────────────────────────────────────────────────────────────────
    // Mirror (C6): --mirror parse policy + end-to-end reflection evidence.
    // ──────────────────────────────────────────────────────────────────

    fn mirror_tmp(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("tess_tui_mirror_{tag}_{}.svg", std::process::id()))
    }

    /// Every `<path .../>` tag: (parsed `d` points, is_filled). A tag is
    /// filled iff it carries a `fill="rgb(` attribute; the outline pass's
    /// bare `<path d="..."/>` carries none.
    fn svg_paths(svg: &str) -> Vec<(Vec<(f64, f64)>, bool)> {
        svg.match_indices("<path ")
            .filter_map(|(i, _)| {
                let rest = &svg[i..];
                let end = rest.find('>')?;
                let tag = &rest[..end];
                let d_start = tag.find("d=\"")? + 3;
                let d_end = tag[d_start..].find('"')?;
                let d = &tag[d_start..d_start + d_end];
                let mut pts = Vec::new();
                for seg in d.split(|c| c == 'M' || c == 'L') {
                    let seg = seg.trim();
                    if seg.is_empty() {
                        continue;
                    }
                    let mut toks = seg.split_whitespace();
                    let x: f64 = toks.next()?.parse().ok()?;
                    let y: f64 = toks.next()?.parse().ok()?;
                    pts.push((x, y));
                }
                Some((pts, tag.contains("fill=\"rgb(")))
            })
            .collect()
    }

    /// Every `<line .../>` tag: (x1, y1, x2, y2).
    fn svg_lines(svg: &str) -> Vec<(f64, f64, f64, f64)> {
        svg.match_indices("<line ")
            .filter_map(|(i, _)| {
                let rest = &svg[i..];
                let end = rest.find('>')?;
                let tag = &rest[..end];
                let get = |key: &str| -> Option<f64> {
                    let needle = format!("{key}=\"");
                    let j = tag.find(&needle)?;
                    let after = &tag[j + needle.len()..];
                    let e = after.find('"')?;
                    after[..e].parse().ok()
                };
                Some((get("x1")?, get("y1")?, get("x2")?, get("y2")?))
            })
            .collect()
    }

    /// The frame center x of an exported SVG: the preamble `<rect>` carries
    /// the world-space region (`x="min.x" y="min.y" width="w" height="h"`).
    fn frame_cx(svg: &str) -> f64 {
        let i = svg.find("<rect ").expect("SVG has no <rect>");
        let rest = &svg[i..];
        let end = rest.find("/>").expect("rect not closed");
        let tag = &rest[..end];
        let get = |key: &str| -> f64 {
            let needle = format!("{key}=\"");
            let j = tag.find(&needle).unwrap_or_else(|| panic!("rect missing {key}: {tag}"));
            let after = &tag[j + needle.len()..];
            let e = after.find('"').expect("rect attribute truncated");
            after[..e].parse().unwrap()
        };
        get("x") + get("width") / 2.0
    }

    /// Assert the on-state is exactly the off-state reflected about the
    /// vertical axis through the frame center: identical preamble, identical
    /// path/line census and order, every x mirrored (`x → 2·cx − x`), every
    /// y unchanged.
    fn assert_mirrored(off: &str, on: &str, what: &str) {
        assert_ne!(on, off, "{what}: the mirror must change at least one coordinate");
        let cut = off.find("<path ").expect("no paths");
        assert_eq!(&off[..cut], &on[..cut], "{what}: the preamble must be byte-identical");
        let cx = frame_cx(off);
        let off_paths = svg_paths(off);
        let on_paths = svg_paths(on);
        assert_eq!(on_paths.len(), off_paths.len(), "{what}: path census must match");
        for (i, ((op, of), (np, nf))) in off_paths.iter().zip(on_paths.iter()).enumerate() {
            assert_eq!(of, nf, "{what}: path {i}: filled/outline role must match");
            assert_eq!(op.len(), np.len(), "{what}: path {i}: vertex count must match");
            for ((ox, oy), (nx, ny)) in op.iter().zip(np.iter()) {
                assert!(
                    (nx - (2.0 * cx - ox)).abs() < 1e-3,
                    "{what}: path {i}: x {ox} mirrored to {nx}, expected {}",
                    2.0 * cx - ox
                );
                assert!((ny - oy).abs() < 1e-3, "{what}: path {i}: y must be unchanged ({oy} -> {ny})");
            }
        }
        let off_lines = svg_lines(off);
        let on_lines = svg_lines(on);
        assert_eq!(on_lines.len(), off_lines.len(), "{what}: wall line census must match");
        for ((ax, ay, bx, by), (kx, ky, dx, dy)) in off_lines.iter().zip(on_lines.iter()) {
            assert!((kx - (2.0 * cx - ax)).abs() < 1e-3, "{what}: wall a.x must mirror");
            assert!((ky - ay).abs() < 1e-3, "{what}: wall a.y must be unchanged");
            assert!((dx - (2.0 * cx - bx)).abs() < 1e-3, "{what}: wall b.x must mirror");
            assert!((dy - by).abs() < 1e-3, "{what}: wall b.y must be unchanged");
        }
    }

    #[test]
    fn mirror_flag_parses_and_excludes_decoration() {
        let a = parse_export(&args(&["--tiling", "square", "--mirror"])).expect("flag parses");
        assert!(a.mirror, "the flag must set the export arg");
        let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
        assert!(!d.mirror, "the flag defaults off");
        // Mutually exclusive with --decoration: a named parse error, not a
        // silent no-op.
        let e = parse_export(&args(&[
            "--tiling",
            "square",
            "--strapwork",
            "45",
            "--decoration",
            "fill",
            "--mirror",
        ]))
        .unwrap_err();
        assert!(e.contains("--mirror"), "{e}");
        assert!(e.contains("--decoration"), "the error must name the collision: {e}");
    }

    #[test]
    fn mirror_export_reflects_chiral_tiling_end_to_end() {
        // The chiral archimedean tiling (p6): the flag-on export is the
        // flag-off export reflected about the frame center — the enantiomorph.
        let off_path = mirror_tmp("chiral_off");
        let on_path = mirror_tmp("chiral_on");
        let base = ["--tiling", "snub-trihexagonal"];
        let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
        super::export(&off).expect("off export");
        let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
        super::export(&on).expect("on export");
        let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
        let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
        assert_mirrored(&off_svg, &on_svg, "snub-trihexagonal");
        let _ = std::fs::remove_file(&off_path);
        let _ = std::fs::remove_file(&on_path);
    }

    #[test]
    fn mirror_export_reflects_walls_end_to_end() {
        // Walls ride the same render pass: --strapwork walls must be
        // reflected too (endpoints only, construction untouched).
        let off_path = mirror_tmp("walls_off");
        let on_path = mirror_tmp("walls_on");
        let base = ["--tiling", "square", "--strapwork", "45"];
        let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
        super::export(&off).expect("off export");
        let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
        super::export(&on).expect("on export");
        let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
        let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
        assert!(svg_lines(&off_svg).len() > 0, "strapwork walls must be present");
        assert_mirrored(&off_svg, &on_svg, "square + strapwork 45");
        let _ = std::fs::remove_file(&off_path);
        let _ = std::fs::remove_file(&on_path);
    }

    #[test]
    fn mirror_export_composes_with_highlight_supertiles_end_to_end() {
        // --highlight-supertiles --mirror: both groups reflect, the
        // heavy stroke stays heavy, the preamble is byte-identical.
        let off_path = mirror_tmp("highlight_off");
        let on_path = mirror_tmp("highlight_on");
        let base = ["--tiling", "chair", "--highlight-supertiles"];
        let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
        super::export(&off).expect("off export");
        let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
        super::export(&on).expect("on export");
        let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
        let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
        assert_mirrored(&off_svg, &on_svg, "chair + highlight + mirror");
        // Chair is a uniform supertile view (every tile level > 0): the base
        // group is empty and correctly skipped, leaving exactly one heavy
        // outline group.
        let groups = on_svg.matches("<g fill=\"none\"").count();
        assert_eq!(groups, 1, "one heavy outline group: {on_svg}");
        assert!(on_svg.contains(r#"stroke-width="0.1600""#), "the heavy group must survive: {on_svg}");
        let _ = std::fs::remove_file(&off_path);
        let _ = std::fs::remove_file(&on_path);
    }

    #[test]
    fn mirror_export_of_achiral_tiling_is_the_reflected_copy() {
        // Achiral (square grid, p4m): the flag still produces the exact
        // reflected copy; a non-symmetric view (--center offset) makes that
        // visibly differ from the off-state bytes.
        let off_path = mirror_tmp("achiral_off");
        let on_path = mirror_tmp("achiral_on");
        let base = ["--tiling", "square", "--center", "2,1"];
        let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
        super::export(&off).expect("off export");
        let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
        super::export(&on).expect("on export");
        let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
        let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
        assert_mirrored(&off_svg, &on_svg, "square + center (achiral)");
        let _ = std::fs::remove_file(&off_path);
        let _ = std::fs::remove_file(&on_path);
    }

    // ──────────────────────────────────────────────────────────────────
    // Parquet deformation (22d): --deform parse policy + resolve_deform.
    // ──────────────────────────────────────────────────────────────────

    use super::resolve_deform;
    use tess_core::strapwork::BuiltInProfile;

    #[test]
    fn deform_parse_errors_are_honest_and_pre_generation() {
        // Unknown profile name.
        let e = parse_export(&args(&["--tiling", "square", "--deform", "xyz", "1"])).unwrap_err();
        assert!(e.contains("unknown --deform profile 'xyz'"), "{e}");
        assert!(e.contains("linear | radial | sine"), "{e}");
        // Wrong arity — too few.
        let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0"]))
            .unwrap_err();
        assert!(e.contains("--deform linear: expected 4 numeric params"), "{e}");
        assert!(e.contains("a b x0 x1"), "{e}");
        // Wrong arity — too many.
        let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0", "1", "2"]))
            .unwrap_err();
        assert!(e.contains("expected 4 numeric params"), "{e}");
        // Bad float.
        let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0", "abc"]))
            .unwrap_err();
        assert!(e.contains("bad float 'abc'"), "{e}");
        assert!(e.contains("(expected x1)"), "{e}");
        // Non-finite.
        let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0", "nan"]))
            .unwrap_err();
        assert!(e.contains("must be a finite float"), "{e}");
        // Degenerate ramp span.
        let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "2", "2"]))
            .unwrap_err();
        assert!(e.contains("x0 and x1 must differ"), "{e}");
        let e = parse_export(&args(&[
            "--tiling", "square", "--deform", "radial", "45", "90", "0", "0", "1", "1",
        ]))
        .unwrap_err();
        assert!(e.contains("r0 and r1 must differ"), "{e}");
        // Mutually exclusive with --strapwork.
        let e = parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--deform", "sine", "60", "15", "1",
        ]))
        .unwrap_err();
        assert!(e.contains("mutually exclusive"), "{e}");
        // --decoration + --deform (no --strapwork) parses — the gate accepts
        // either overlay flag.
        let a = parse_export(&args(&[
            "--tiling", "square", "--deform", "sine", "60", "15", "1", "--decoration", "outline",
        ]))
        .expect("--decoration with --deform parses");
        assert_eq!(a.decoration, Some(tess_core::strapwork::Decoration::Outline));
        assert!(a.strapwork.is_none());
    }

    #[test]
    fn resolve_deform_policy() {
        // Unknown substrate: no validated envelope → honest named error.
        let e = resolve_deform(
            BuiltInProfile::Linear { a: 45.0, b: 90.0, x0: 0.0, x1: 1.0 },
            None,
            "unknown-substrate",
        )
        .err()
        .expect("no validated envelope is an error");
        assert!(e.contains("no validated δ-envelope"), "{e}");
        assert!(e.contains("unknown-substrate"), "{e}");

        // Entirely disjoint nominal range → named error, envelope listed.
        let e = resolve_deform(
            BuiltInProfile::Linear { a: 120.0, b: 150.0, x0: 0.0, x1: 1.0 },
            Some(&[45.0, 90.0]),
            "square",
        )
        .err()
        .expect("disjoint range is an error");
        assert!(e.contains("params outside envelope"), "{e}");
        assert!(e.contains("45.0°"), "{e}");
        assert!(e.contains("90.0°"), "{e}");
        assert!(e.contains("outside the validated δ-envelope"), "{e}");

        // Partial overlap: envelope intersects the nominal range → OK,
        // points snap to the nearest closed angle (tie → lower).
        let f = resolve_deform(
            BuiltInProfile::Sine { mid: 75.0, amp: 15.0, k: 1.0 },
            Some(&[60.0, 90.0]),
            "trihexagonal",
        )
        .expect("intersecting envelope");
        assert_eq!(f(tess_core::Vec2::new(0.0, 0.0)), 60.0); // 75° tie → lower
        assert_eq!(f(tess_core::Vec2::new(std::f64::consts::FRAC_PI_2, 0.0)), 90.0); // 90° — 60 vs 90: 30 vs 0

        // Partial overlap, values beyond the interpolation span still snap.
        let f = resolve_deform(
            BuiltInProfile::Linear { a: 45.0, b: 90.0, x0: 0.0, x1: 2.0 },
            Some(&[60.0, 90.0]),
            "trihexagonal",
        )
        .expect("envelope intersects nominal range");
        // At x0: raw 45° → 60 (30 vs 45).
        assert_eq!(f(tess_core::Vec2::new(0.0, 0.0)), 60.0);
        // Mid-span: raw 67.5° → 60 (7.5 vs 22.5).
        assert_eq!(f(tess_core::Vec2::new(1.0, 0.0)), 60.0);
        // Beyond the span (x1 < x): raw 112.5° → 90 (30 vs 22.5).
        assert_eq!(f(tess_core::Vec2::new(3.0, 0.0)), 90.0);
    }

    #[test]
    fn pattern_gray_export_emits_only_gray_fills() {
        // End-to-end through the export path: --mode pattern-gray threads
        // parse_export → render_svg_with_walls → tile_rgb. Every tile fill
        // in the emitted SVG is monochrome and one of PATTERN_GRAY_PALETTE;
        // no hue palette value appears (index-0 light gray is excluded
        // from the hue set — it is deliberately shared). The same tiling
        // exported in pattern mode emits hue fills — the mode is honored
        // through the same code path.
        let tmp = std::env::temp_dir().join(format!("tess_tui_pg_{}.svg", std::process::id()));
        let tmp_pattern = std::env::temp_dir().join(format!("tess_tui_pg_pattern_{}.svg", std::process::id()));
        let base = ["--tiling", "square", "--width", "640", "--height", "640"];
        let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv.extend([
            "--mode".to_string(),
            "pattern-gray".to_string(),
            "--out".to_string(),
            tmp.to_string_lossy().to_string(),
        ]);
        super::export(&argv).expect("pattern-gray export succeeds");
        let svg = std::fs::read_to_string(&tmp).expect("SVG readable");

        let table = tess_core::paint::PATTERN_GRAY_PALETTE;
        let hue: std::collections::BTreeSet<(u8, u8, u8)> = tess_core::paint::PALETTE
            .iter()
            .skip(1)
            .map(|&c| tess_core::paint::rgb(c))
            .collect();
        let mut gray_fills = std::collections::BTreeSet::new();
        for fragment in svg.split("<path ").skip(1) {
            let Some(i) = fragment.find("fill=\"rgb(") else { continue };
            let rest = &fragment[i + "fill=\"rgb(".len()..];
            let end = rest.find(')').unwrap();
            let v: Vec<u8> = rest[..end]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(v.len(), 3, "fill must be rgb(r,g,b)");
            assert_eq!(v[0], v[1], "fill not monochrome: {v:?}");
            assert_eq!(v[1], v[2], "fill not monochrome: {v:?}");
            assert!(
                !hue.contains(&(v[0], v[1], v[2])),
                "hue palette value leaked: {v:?}"
            );
            let hex = (v[0] as u32) << 16 | (v[1] as u32) << 8 | v[2] as u32;
            assert!(
                table.contains(&hex),
                "fill {hex:#x} not in PATTERN_GRAY_PALETTE"
            );
            gray_fills.insert(hex);
        }
        assert!(
            gray_fills.len() >= 2,
            "checker-seed square should emit both seed-0 and seed-1 fills: {gray_fills:?}"
        );

        let mut argv_p: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv_p.extend([
            "--mode".to_string(),
            "pattern".to_string(),
            "--out".to_string(),
            tmp_pattern.to_string_lossy().to_string(),
        ]);
        super::export(&argv_p).expect("pattern export succeeds");
        let svg_p = std::fs::read_to_string(&tmp_pattern).expect("SVG readable");
        let hue_fills: std::collections::BTreeSet<(u8, u8, u8)> = svg_p
            .split("<path ")
            .skip(1)
            .filter_map(|fragment| {
                let i = fragment.find("fill=\"rgb(")?;
                let rest = &fragment[i + "fill=\"rgb(".len()..];
                let end = rest.find(')').unwrap();
                let v: Vec<u8> = rest[..end]
                    .split(',')
                    .map(|s| s.parse().unwrap())
                    .collect();
                (v.len() == 3).then(|| (v[0], v[1], v[2]))
            })
            .collect();
        assert!(
            hue_fills.iter().any(|&f| f.0 != f.1 || f.1 != f.2),
            "pattern mode must emit the hue palette, not the gray ramp"
        );

        let _ = std::fs::remove_file(&tmp);
        let _ = std::fs::remove_file(&tmp_pattern);
    }

    #[test]
    fn fig_3_7_strip_smoke_is_deterministic() {
        // Canonical Fig. 3.7 shape: square substrate, wide-aspect strip
        // window, linear ramp 45° → 90° across the window (tight stars →
        // open crosses along x).
        let svg_a = std::env::temp_dir().join(format!(
            "tess_tui_smoke_a_{}.svg",
            std::process::id()
        ));
        let svg_b = std::env::temp_dir().join(format!(
            "tess_tui_smoke_b_{}.svg",
            std::process::id()
        ));
        let argv = &[
            "--tiling", "square", "--width", "1600", "--height", "400",
            "--deform", "linear", "45", "90", "-40", "40", "--out",
        ];
        for out in [&svg_a, &svg_b] {
            let mut argv2: Vec<String> = argv.iter().map(|s| s.to_string()).collect();
            argv2.push(out.to_string_lossy().to_string());
            super::export(&argv2).expect("Fig. 3.7 strip export succeeds");
        }
        let svg = std::fs::read_to_string(&svg_a).expect("SVG A readable");
        assert!(svg.contains("<line"), "deformed walls must render as <line> elements");
        let bytes_a = std::fs::read(&svg_a).unwrap();
        let bytes_b = std::fs::read(&svg_b).unwrap();
        assert_eq!(bytes_a, bytes_b, "two runs must produce identical bytes");
        let _ = std::fs::remove_file(&svg_a);
        let _ = std::fs::remove_file(&svg_b);
    }

    #[test]
    fn center_flags_parse() {
        // Default: no flag = origin-centered, no panic.
        let a = parse_export(&args(&["--tiling", "square"])).expect("defaults");
        assert_eq!(a.center, None);
        // Acceptance: world coordinates, negative values, whitespace-free.
        let a = parse_export(&args(&[
            "--tiling",
            "square",
            "--center",
            "60,-17.5",
        ]))
        .expect("valid --center");
        assert_eq!(a.center, Some((60.0, -17.5)));
        // Acceptance: decimal x, zero y.
        let a = parse_export(&args(&[
            "--tiling",
            "square",
            "--center",
            "-33.91,0",
        ]))
        .expect("negative x, zero y");
        assert_eq!(a.center, Some((-33.91, 0.0)));
    }

    #[test]
    fn center_flags_reject_bad_values() {
        // Malformed: missing comma.
        let e = parse_export(&args(&["--tiling", "square", "--center", "60"])).unwrap_err();
        assert!(e.contains("expected X,Y"), "{e}");
        // Malformed: bad x.
        let e = parse_export(&args(&["--tiling", "square", "--center", "abc,0"])).unwrap_err();
        assert!(e.contains("--center x"), "{e}");
        // Malformed: bad y.
        let e = parse_export(&args(&["--tiling", "square", "--center", "0,abc"])).unwrap_err();
        assert!(e.contains("--center y"), "{e}");
        // Non-finite must not flow through (same contract as --scale).
        let e = parse_export(&args(&["--tiling", "square", "--center", "NaN,0"])).unwrap_err();
        assert!(e.contains("must be a finite number"), "{e}");
        let e = parse_export(&args(&["--tiling", "square", "--center", "0,inf"])).unwrap_err();
        assert!(e.contains("must be a finite number"), "{e}");
        // Missing value entirely.
        let e = parse_export(&args(&["--tiling", "square", "--center"])).unwrap_err();
        assert!(e.contains("--center"), "{e}");
    }

    #[test]
    fn center_region_translation_is_byte_consistent() {
        // The region math must translate, not recenter: --center 0,0 is
        // byte-identical to the no-flag default, and --center 60,0 differs.
        let svg_a = std::env::temp_dir().join(format!(
            "tess_tui_center_a_{}.svg",
            std::process::id()
        ));
        let svg_b = std::env::temp_dir().join(format!(
            "tess_tui_center_b_{}.svg",
            std::process::id()
        ));
        let svg_c = std::env::temp_dir().join(format!(
            "tess_tui_center_c_{}.svg",
            std::process::id()
        ));
        let base = &["--tiling", "square", "--width", "400", "--height", "300"];
        let mut argv_a: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv_a.push("--out".into());
        argv_a.push(svg_a.to_string_lossy().into());
        super::export(&argv_a).expect("origin-centered export succeeds");
        let mut argv_b: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv_b.push("--center".into());
        argv_b.push("0,0".into());
        argv_b.push("--out".into());
        argv_b.push(svg_b.to_string_lossy().into());
        super::export(&argv_b).expect("--center 0,0 export succeeds");
        let mut argv_c: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        argv_c.push("--center".into());
        argv_c.push("60,0".into());
        argv_c.push("--out".into());
        argv_c.push(svg_c.to_string_lossy().into());
        super::export(&argv_c).expect("--center 60,0 export succeeds");
        let bytes_a = std::fs::read(&svg_a).unwrap();
        let bytes_b = std::fs::read(&svg_b).unwrap();
        let bytes_c = std::fs::read(&svg_c).unwrap();
        assert_eq!(bytes_a, bytes_b, "--center 0,0 must be byte-identical to the default");
        assert_ne!(bytes_a, bytes_c, "--center 60,0 must shift the view");
        let _ = std::fs::remove_file(&svg_a);
        let _ = std::fs::remove_file(&svg_b);
        let _ = std::fs::remove_file(&svg_c);
    }

    // ──────────────────────────────────────────────────────────────────
    // Dual overlay (C2): --dual-overlay parse policy, named errors and
    // the two-group render. The off-state is byte-identical to the plain
    // render (guaranteed by construction — the plain arm never touches
    // the overlay), and the on-state emits two named groups whose fills
    // equal the tile counts.
    // ──────────────────────────────────────────────────────────────────

    fn dual_tmp(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("tess_tui_dual_{tag}_{}.svg", std::process::id()))
    }

    /// The balanced-tag interior of the first `<g id="NAME">` group in the
    /// SVG: everything between the marker and the matching `</g>`.
    fn dual_group_slice<'a>(svg: &'a str, marker: &str) -> &'a str {
        let start = svg.find(marker).unwrap_or_else(|| panic!("missing {marker}")) + marker.len();
        let mut depth = 1usize;
        let mut pos = start;
        loop {
            let next_open = svg[pos..].find("<g ").map(|i| pos + i);
            let next_close = svg[pos..].find("</g>").map(|i| pos + i);
            match (next_open, next_close) {
                (Some(o), Some(c)) if c < o => { depth -= 1; pos = c + 4; }
                (Some(o), _) => { depth += 1; pos = o + 3; }
                (None, Some(c)) => { depth -= 1; pos = c + 4; }
                (None, None) => panic!("unbalanced group {marker:?}"),
            }
            if depth == 0 {
                return &svg[start..pos - 4];
            }
        }
    }

    /// The (primal, dual) tile counts for `tiling_id` at the default export
    /// view (400×400px, scale 1, rotation 0) — the same params and region
    /// the CLI builds, replicated here so the test can pin the per-group
    /// fill census against the generator's output.
    fn dual_expected_tile_counts(tiling_id: &str) -> (usize, usize) {
        use tess_core::Tiling;
        let registry = crate::export_registry();
        let tiling = registry.get(tiling_id).expect("tiling registered");
        let mut params = tess_core::params::ParamSet::default_for(tiling.params());
        params.set(
            tess_tilings::lattice::SCALE_ID,
            tess_core::params::ParamValue::Float(1.0),
        );
        params.set(
            tess_tilings::lattice::ROTATION_ID,
            tess_core::params::ParamValue::Angle(0.0),
        );
        let world_h = 20.0f64;
        let world_w = world_h * 400.0 / 400.0;
        let region = tess_core::BBox::new(
            tess_core::Vec2::new(-world_w / 2.0, -world_h / 2.0),
            tess_core::Vec2::new(world_w / 2.0, world_h / 2.0),
        );
        let result = tiling.generate(&params, &tess_core::Query { region });
        assert!(result.message.is_none(), "primal refused: {:?}", result.message);
        let card = tess_tilings::dual::dual_primal_for(tiling_id).expect("card is not dualizable");
        let dual = tess_tilings::dual::dual(&card, &params).expect("dual is degenerate");
        let dual_result = dual.generate(&params, &tess_core::Query { region });
        assert!(dual_result.message.is_none(), "dual refused: {:?}", dual_result.message);
        (result.tiles.len(), dual_result.tiles.len())
    }

    #[test]
    fn dual_overlay_flag_parses_and_defaults_off() {
        let a = parse_export(&args(&["--tiling", "square", "--dual-overlay"])).expect("flag parses");
        assert!(a.dual_overlay, "the flag must set the export arg");
        let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
        assert!(!d.dual_overlay, "the flag defaults off");
        // Mutually exclusive with --decoration — named parse error.
        let e = parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--decoration", "fill", "--dual-overlay",
        ]))
        .unwrap_err();
        assert!(e.contains("--dual-overlay"), "{e}");
        assert!(e.contains("--decoration"), "the error must name the collision: {e}");
        // Rejects --medallion-weave with a named parse error.
        let e = parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--medallion-weave", "--dual-overlay",
        ]))
        .unwrap_err();
        assert!(e.contains("--dual-overlay"), "{e}");
        assert!(e.contains("--medallion-weave"), "the error must name the collision: {e}");
    }

    #[test]
    fn dual_overlay_off_state_is_byte_identical_to_plain_render() {
        // No --dual-overlay: the export must be byte-identical to the
        // plain (pre-flag) library render — the flag must never reshape
        // the plain path.
        let out = dual_tmp("off");
        let mut argv: Vec<String> = [
            "--tiling", "tetrakis-square", "--width", "400", "--height", "400",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
        super::export(&argv).expect("off export");
        let plain = std::fs::read_to_string(&out).expect("SVG readable");
        assert!(!plain.contains(r#"<g id="primal">"#), "off-state must have no primal group");
        assert!(!plain.contains(r#"<g id="dual">"#), "off-state must have no dual group");

        // Same args through the library directly — the same plain render.
        let registry = crate::export_registry();
        let tiling = registry.get("tetrakis-square").expect("tetrakis-square registered");
        let mut params = tess_core::params::ParamSet::default_for(tiling.params());
        params.set(
            tess_tilings::lattice::SCALE_ID,
            tess_core::params::ParamValue::Float(1.0),
        );
        params.set(
            tess_tilings::lattice::ROTATION_ID,
            tess_core::params::ParamValue::Angle(0.0),
        );
        let region = tess_core::BBox::new(
            tess_core::Vec2::new(-10.0, -10.0),
            tess_core::Vec2::new(10.0, 10.0),
        );
        let result = tiling.generate(&params, &tess_core::Query { region });
        assert!(result.message.is_none(), "primal refused: {:?}", result.message);
        let direct = tess_core::svg::render_svg_with_walls_highlight(
            &result.tiles,
            &region,
            tess_core::view::ColorMode::Pattern,
            &[],
            false,
        );
        assert_eq!(plain, direct, "off-state export must be byte-identical to the plain library render");
        let _ = std::fs::remove_file(&out);
    }

    #[test]
    fn dual_overlay_export_emits_two_named_groups_with_tile_counts() {
        // One machine dual (kuniform-dual-p6m), one Laves-family card
        // (tetrakis-square), and the three isohedral pilots (ih1/ih27/
        // ih77): each emits two named groups, the primal group painting
        // before the dual, and each group's fill/path census equal the
        // generator's tile count (1 fill + 1 outline path per tile).
        // The pilots' (primal, dual) counts are pinned to the review
        // spike-derived numbers at this exact view (400×400px, world
        // 20×20, scale 1, rotation 0).
        const IH_PILOT_PINS: [(&str, (usize, usize)); 3] = [
            ("ih1-p1-hexagon", (367, 724)),
            ("ih27-pgg-pentagon", (676, 937)),
            ("ih77-p6m-triangle", (1560, 743)),
        ];
        for tiling_id in [
            "tetrakis-square",
            "kuniform-dual-p6m",
            "hexagon",
            "ih1-p1-hexagon",
            "ih27-pgg-pentagon",
            "ih77-p6m-triangle",
        ] {
            let out = dual_tmp(tiling_id);
            let mut argv: Vec<String> = [
                "--tiling", tiling_id, "--dual-overlay",
                "--width", "400", "--height", "400",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect();
            argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
            super::export(&argv).expect("on export");
            let svg = std::fs::read_to_string(&out).expect("SVG readable");

            let p = svg.find(r#"<g id="primal">"#).expect("primal group");
            let d = svg.find(r#"<g id="dual">"#).expect("dual group");
            assert!(p < d, "{tiling_id}: primal must paint before the dual");

            let (primal_n, dual_n) = dual_expected_tile_counts(tiling_id);
            if let Some((_, want)) =
                IH_PILOT_PINS.iter().find(|(id, _)| *id == tiling_id)
            {
                assert_eq!(
                    (primal_n, dual_n),
                    *want,
                    "{tiling_id}: pinned pilot counts at the default export view"
                );
            }
            let p_slice = dual_group_slice(&svg, r#"<g id="primal">"#);
            let d_slice = dual_group_slice(&svg, r#"<g id="dual">"#);
            assert_eq!(
                p_slice.matches(r#"fill="rgb("#).count(),
                primal_n,
                "{tiling_id}: primal fills must equal the tile count"
            );
            assert_eq!(
                p_slice.matches("<path ").count(),
                2 * primal_n,
                "{tiling_id}: primal paths must be 2 × the tile count"
            );
            assert_eq!(
                d_slice.matches(r#"fill="rgb("#).count(),
                dual_n,
                "{tiling_id}: dual fills must equal the tile count"
            );
            assert_eq!(
                d_slice.matches("<path ").count(),
                2 * dual_n,
                "{tiling_id}: dual paths must be 2 × the tile count"
            );
            let _ = std::fs::remove_file(&out);
        }
    }

    #[test]
    fn dual_overlay_export_is_coercion_free_for_ih27_pgg_pentagon() {
        // Flipped refusal test: ih27-pgg-pentagon — one of the 81
        // isohedral cards — is dualizable now, and exports the two named
        // groups with the spike-pinned counts (primal 676, dual 937 at
        // 400×400 / world 20×20 / scale 1 / rotation 0).
        let out = dual_tmp("ih27-pgg-pentagon");
        let mut argv: Vec<String> = [
            "--tiling", "ih27-pgg-pentagon", "--dual-overlay",
            "--width", "400", "--height", "400",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
        super::export(&argv).expect("ih27-pgg-pentagon is dualizable");
        let svg = std::fs::read_to_string(&out).expect("SVG readable");
        let p = svg.find(r#"<g id="primal">"#).expect("primal group");
        let d = svg.find(r#"<g id="dual">"#).expect("dual group");
        assert!(p < d, "primal must paint before the dual");
        let (primal_n, dual_n) = dual_expected_tile_counts("ih27-pgg-pentagon");
        assert_eq!((primal_n, dual_n), (676, 937), "pinned ih27 pilot counts");
        assert_eq!(
            dual_group_slice(&svg, r#"<g id="dual">"#)
                .matches(r#"fill="rgb("#)
                .count(),
            dual_n,
            "dual fills must equal the tile count"
        );
        let _ = std::fs::remove_file(&out);
    }

    #[test]
    fn dual_overlay_refuses_non_dualizable_cards_by_name() {
        // The refusal re-target after the 81 isohedral cards joined the
        // dualizable set: `chair` (a reptile — non-lattice) still refuses
        // with a named error that states the 31 + 81 surface, and no
        // partial SVG is written.
        let out = dual_tmp("chair");
        let mut argv: Vec<String> = [
            "--tiling", "chair", "--dual-overlay",
            "--width", "100", "--height", "100",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
        let err = super::export(&argv).expect_err("chair is not dualizable");
        assert!(err.contains("not dualizable"), "{err}");
        assert!(err.contains("chair"), "{err}");
        assert!(err.contains("31 LatticeTiling"), "{err}");
        assert!(err.contains("81 isohedral"), "{err}");
        assert!(!out.exists(), "no partial SVG must be written on refusal");
    }

    #[test]
    fn dual_overlay_on_state_goldens_ih1_ih27() {
        // The new on-state golden pins (house M251 pattern): the two ih
        // pilot dual exports at the recorded argv, byte length + FNV-1a
        // 64. The dual face order is deterministic by construction — the
        // orbit table is a BTreeMap keyed on the 1e6-grid fractional
        // lattice coordinates, faces emitted in key order with each
        // orbit's representative the lexicographically first (a, k)
        // contribution — so the bytes re-derive exactly (re-rendered
        // three times, byte-compared, at pin capture).
        let cases: &[(&str, &[&str], u64, usize)] = &[
            (
                "dual_ih1",
                &[
                    "--tiling", "ih1-p1-hexagon", "--dual-overlay",
                    "--width", "400", "--height", "400",
                ],
                // Re-pinned at the F6 two-tone fallback: ih1's primal group
                // is an all-slot-0 Pattern render, so its 367 fills now read
                // the two-tone law (183 land on blue). Color-only — the
                // bytes with every ` fill="rgb(…)"` attribute stripped are
                // identical to the pre-fix render (old pin: 387105 B /
                // 4920093126393626606). See tess-tilings/tests/
                // pattern_collapse_fallback.rs.
                16416037410266650217,
                386922,
            ),
            (
                "dual_ih27",
                &[
                    "--tiling", "ih27-pgg-pentagon", "--dual-overlay",
                    "--width", "400", "--height", "400",
                ],
                5005439763688169238,
                563466,
            ),
        ];
        for (tag, base, want_hash, want_len) in cases {
            let svg = export_svg(tag, base, &[]);
            assert_eq!(
                svg.len(),
                *want_len,
                "{tag}: on-state byte length {} != pinned {want_len}",
                svg.len()
            );
            let got = fnv1a64(svg.as_bytes());
            assert_eq!(
                got,
                *want_hash,
                "{tag}: on-state FNV-1a 64 {got} != pinned {want_hash}"
            );
        }
    }

    #[test]
    fn dual_overlay_composes_with_mirror_end_to_end() {
        // --dual-overlay --mirror: both groups reflect identically about
        // the frame center; the whole file (preamble, primal group, dual
        // group) mirrors exactly. Uses an offset view so the reflected
        // copy is visibly distinct from the off-state.
        let off_path = dual_tmp("mirror_off");
        let on_path = dual_tmp("mirror_on");
        let base = ["--tiling", "square", "--dual-overlay", "--center", "2,1", "--width", "400", "--height", "400"];
        let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
        super::export(&off).expect("off export");
        let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
        super::export(&on).expect("on export");
        let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
        let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
        for svg in [&off_svg, &on_svg] {
            assert!(svg.contains(r#"<g id="primal">"#), "primal group present");
            assert!(svg.contains(r#"<g id="dual">"#), "dual group present");
        }
        assert_mirrored(&off_svg, &on_svg, "square + dual-overlay + mirror");
        let _ = std::fs::remove_file(&off_path);
        let _ = std::fs::remove_file(&on_path);
    }

    #[test]
    fn dual_overlay_self_dual_square_writes_svg() {
        // Square is self-dual (the dual is the same grid shifted by half a
        // cell): a render-level note is emitted, never a refusal — the SVG
        // is still written, both groups present.
        let out = dual_tmp("self_dual");
        let mut argv: Vec<String> = [
            "--tiling", "square", "--dual-overlay", "--width", "400", "--height", "400",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
        super::export(&argv).expect("self-dual square export must succeed");
        let svg = std::fs::read_to_string(&out).expect("SVG readable");
        assert!(svg.contains(r#"<g id="primal">"#), "primal group present");
        assert!(svg.contains(r#"<g id="dual">"#), "dual group present");
        let _ = std::fs::remove_file(&out);
    }

    fn strap_tmp(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("tess_tui_strap_{tag}_{}.svg", std::process::id()))
    }

    #[test]
    fn strap_lines_double_export_byte_identical_and_pinned() {
        // Determinism pin for the strap-line style (user ruling
        // 2026-12-04): ah-oct-50-70, 480×480 @ scale 1.0, pattern mode
        // (the export default), flag on — two exports byte-identical,
        // and the bytes pinned (size + FNV-1a-64) so any accidental law
        // change fails here before it reaches a report. The pin values
        // are recorded in
        // .scratch/pane-rebuild/strap-lines/REPORT.md.
        let p1 = strap_tmp("pin_a");
        let p2 = strap_tmp("pin_b");
        for p in [&p1, &p2] {
            let mut argv: Vec<String> = [
                "--tiling", "ah-oct-50-70",
                "--width", "480", "--height", "480",
                "--scale", "1.0",
                "--strap-lines",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect();
            argv.extend(["--out".to_string(), p.to_string_lossy().to_string()]);
            super::export(&argv).expect("strap-lines export");
        }
        let b1 = std::fs::read(&p1).expect("read pin_a");
        let b2 = std::fs::read(&p2).expect("read pin_b");
        assert_eq!(b1, b2, "the double export must be byte-identical");
        let svg = String::from_utf8(b1.clone()).expect("utf8");
        // The thinned law on the card's 20×20 view: base stroke
        // 0.004·20 = 0.0800, × 0.3 = 0.0240 on the boundary group — and
        // the heavy value gone.
        assert!(
            svg.contains(r#"stroke-width="0.0240""#),
            "the boundary group must carry the thinned stroke law"
        );
        assert!(
            !svg.contains(r#"stroke-width="0.0800""#),
            "the heavy border stroke must not survive the style"
        );
        // The pin.
        let mut h: u64 = 0xcbf29ce484222325;
        for b in &b1 {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        const EXPECTED_BYTES: usize = 247_103;
        const EXPECTED_FNV: u64 = 0x7c676e45_80235810;
        assert_eq!(b1.len(), EXPECTED_BYTES, "byte-size pin drifted");
        assert_eq!(h, EXPECTED_FNV, "FNV-1a-64 pin drifted");
        let _ = std::fs::remove_file(&p1);
        let _ = std::fs::remove_file(&p2);
    }
}
