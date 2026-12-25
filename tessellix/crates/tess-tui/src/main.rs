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
//!                                  decoration / bands layer (default
//!                                  0.1 at scale 1; under
//!                                  --strapwork-bands, absent → the
//!                                  w85-derived default
//!                                  bands_default_band_w)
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
//!     [--prototile-insets]       prototile-inset overlay for the 17 shaped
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
    /// Whether `--band-w` was explicitly passed on the CLI (the
    /// `scale: Option<f64>` "flag absent" contract, bool form). The
    /// bands carrier reads it to choose between the explicit width and
    /// the w85-derived default (`bands_default_band_w`); the strict
    /// decoration paths ignore it (their default stays the historical
    /// 0.1).
    band_w_explicit: bool,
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
    /// `--prototile-insets`: prototile-inset overlay for the 17 shaped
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
    /// `--strapwork-bands`: the islamic-scoped strapwork mode (M245;
    /// bands v6). A self-contained decoration render that draws the
    /// displayed tiling's OWN BASE POLYGON EDGES (the edge graph —
    /// `edge_walls`, shared edges deduplicated; the round-4 visual
    /// ruling: the straps follow the base polygons, NOT a derived
    /// contact wall map) as THICK RIBBONS. Crossings are censused and
    /// woven in BOTH regimes (v6 D1): the plan splits the walls at
    /// interior proper crossings first, so every pass-through becomes a
    /// map vertex the census, the per-component parity and the break
    /// machinery see; the regime word reports whether the map weaves
    /// (≥ 1 break generated — full interlace, the Kaplan regime) or not
    /// (flat bands, butt caps at the open strand ends) — never a
    /// treatment refusal, and the parity provenance / continuous counts
    /// ride the verdict as riders — the verdict annotated
    /// honestly on stderr (the source-tagged `edge_bands_annotation`) and
    /// as an SVG comment (the regime-only `bands_annotation`). NOT a
    /// face mosaic: the base tiling stays visible between the bands (the
    /// SVG export's paper shows through). It is scoped to the
    /// islamic-family substrate ids and is mutually exclusive with
    /// `--decoration` (the two are different decoration renders; this
    /// one fixes the bands style). `--strapwork DEG` is NOT required (the
    /// bands are δ-free); when both are given the bands ride the edge
    /// walls and δ drives only the construction-line layer. It is a
    /// byte no-op when absent (off-state byte identity is the acceptance
    /// contract). Band width: `--band-w` when given, else the w85-derived
    /// default (`bands_default_band_w` — the Wichmann W85 strap
    /// width:spine proportion, the measured window's midpoint 0.126, of
    /// the EDGE map's mean spine length — the base tiling's own edge
    /// scale); an invalid band width fails through the same
    /// `DecorationError` channel as `--decoration`: no SVG, exit 1 —
    /// there is no silent fallback.
    strapwork_bands: bool,
    /// `--palette MODE`: the role→color taxonomy of the
    /// `--strapwork-bands` render — the strand-class recolour law
    /// (`svg::band_paint_rgb`). Each mode re-combines the existing named
    /// tones (no tone is invented): `classic` is the shipped rule
    /// (strand class 0 = ochre, class 1 = lapis, higher classes = bone;
    /// the common single-weave map is ONE class, so the whole weave reads
    /// as the uniform ochre W85 strap), `invert` swaps the two class arms
    /// (the swap is exact per strand — on a single-component map the one
    /// live arm simply reads lapis instead of ochre), `mono-ochre`
    /// collapses every class to ochre (flat-strap reading; byte-identical
    /// to `classic` on a single-class map). Non-`classic` modes require `--strapwork-bands` — they
    /// recolour only the bands' strands and the flag never touches the
    /// `--decoration` styles' face schemes — so they are named parse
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
        band_w_explicit: false,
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
                a.band_w_explicit = true;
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
    if a.band_w_explicit && a.decoration.is_none() && !a.strapwork_bands {
        return Err("--band-w requires --decoration or --strapwork-bands".into());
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
            "--strapwork-bands is not applicable with --decoration (both select a decoration render; --strapwork-bands fixes the bands style)"
                .into(),
        );
    }
    // v4: --strapwork-bands no longer requires --strapwork — the bands
    // ride the base polygon edges of the rendered tiling
    // (`edge_walls`), not a derived contact wall map, so there is no
    // wall-map angle for the mode to demand. When BOTH flags are given,
    // bands win on the edge walls; the contact angle δ then drives only
    // the construction-line layer (`--construction-lines`, which composes
    // with bands as gate context only) and is otherwise unused here.
    if a.strapwork_bands && !tess_tilings::islamic_scope(&a.tiling) {
        let tiling_name = a.tiling.clone();
        return Err(format!(
            "--strapwork-bands applies only to islamic-family substrates; tiling '{tiling_name}' is not an islamic substrate"
        ));
    }
    // The built-in strapwork cards (user ruling 2026-12-17): the card's
    // implementation draws its own interlace as emitted ink tiles, so the
    // bands render would only clutter the built-in drawing — a named
    // refusal, never a silent no-op (and never a toggle on the pane).
    if a.strapwork_bands && tess_tilings::families::has_builtin_strapwork(&a.tiling) {
        return Err(format!(
            "--strapwork-bands is not available on tiling '{}': the card draws its own built-in strapwork (emitted ink tiles); the bands render would only clutter it",
            a.tiling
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
            "--palette {} requires --strapwork-bands (the palette modes recolour the strand classes of the strapwork-bands render; classic is the shipped default everywhere else)",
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
    let svg = tess_core::svg::render_svg_with_options(
        primal_tiles,
        region,
        a.mode,
        tess_core::svg::RenderOptions {
            walls,
            highlight_supertiles: a.highlight_supertiles,
            mirror: a.mirror,
            toggles: tess_core::svg::AperiodicToggles {
                highlight_reflected: a.highlight_reflected,
                large_tile_outline: a.large_tile_outline,
            },
            dual: Some(&dual_result.tiles),
            ..Default::default()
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
            Some(_) if a.construction_lines => {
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
        // The strapwork-bands carrier (bands v6): THICK RIBBONS along the
        // BASE POLYGON EDGES of the displayed tiling — not the face mosaic
        // of the Fill style, and NOT a derived contact wall map (the
        // round-4 visual ruling: the straps follow the base polygons).
        // The wall source is `edge_walls(&result.tiles)` — every unique
        // polygon edge, shared edges deduplicated — fed to the same bands
        // entry [`tess_core::strapwork::plan_decoration_bands`]. Crossings
        // are censused and woven in BOTH regimes (v6 D1): the plan splits
        // the walls at interior proper crossings first, so a mid-segment
        // X pass-through is a map vertex and the census, parity and break
        // machinery see it; the regime word then reports whether the map
        // weaves (≥ 1 break generated) or not — never a treatment refusal.
        // The base tiling stays visible
        // between the bands — in this SVG export the paper shows through
        // (the decoration render is paper + decoration only); the GUI
        // canvas keeps its base layer underneath. Band width: explicit
        // `--band-w` wins; absent, the w85-derived default
        // (`bands_default_band_w` — the Wichmann W85 strap width:spine
        // proportion, BAND_SPINE_RATIO_W85 × the EDGE map's mean spine
        // length — the base tiling's own edge scale). The `--palette`
        // modes recolour the strand classes
        // (`svg::band_paint_rgb_mode`); the common single-weave map is
        // one class, so classic reads as the uniform ochre W85 strap.
        // The `--mode` color selector is obeyed too (bugfix): under
        // `gray`/`pattern-gray` the named strap tones read by their
        // Rec.709 luma (`svg::gray_tone`) — the straps no longer paint
        // hue in the modes whose contract is "structure without hue";
        // every other mode is byte-identical to the palette-only
        // reading. The honest DecorationError for an
        // invalid band width surfaces exactly like `--decoration`: no SVG,
        // exit 1 — never a silent fallback. δ (`--strapwork`) no longer
        // gates this mode: when both are given, bands ride the edge walls
        // and δ drives only the construction-line layer. (Mutual
        // exclusivity with --decoration is validated above, so `med` is
        // None here unless --construction-lines is set — under it the
        // construction map rides the same bands path and the medallion
        // gate context is simply unused by the bands style.)
        // Round-7 canonical plan: periodic cards plan from the canonical
        // pattern graph (torus census for verdict/width/classes) with the
        // region's local clipped geometry; non-periodic cards fall back to
        // the region-local plan. The explicit --band-w override wins over
        // the canonical W85 anchor.
        let eff_tiling: &dyn tess_core::Tiling = match &rebuilt {
            Some(rt) => rt,
            None => tiling,
        };
        let plan = tess_core::strapwork::plan_decoration_bands_for_tiling(
            eff_tiling,
            &params,
            &result,
            &region,
            if a.band_w_explicit { Some(a.band_w) } else { None },
        )
        .map_err(|e| e.to_string())?;
        // The honest verdict (D4, v5; riders v6): the source-tagged
        // edge-bands note — "edge bands (base polygon edges) — interlace |
        // flat (no woven crossings), S strands · W woven crossings · F
        // flush joins · C caps", plus the " · N polar-fallback crossings"
        // rider when a contradictory crossing component fell back and the
        // " · N crossings drawn continuous (no break geometry)" rider when
        // the census counts pass-throughs the break geometry refuses
        // (tangential/degenerate). The SVG comment channel keeps the
        // regime-only `bands_annotation` (the renderer's shared string —
        // the same layering facts and the same riders).
        if let Some(note) = tess_core::strapwork::edge_bands_annotation(&plan) {
            eprintln!("note: {note}");
        }
        (
            tess_core::svg::render_svg_decorated_in_mode(
                &region,
                &plan,
                a.palette.face_paint(),
                a.mode,
            ),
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
            // The strap-line style (user ruling 2026-12-04): thin
            // boundary pen lines over the mode's own fills. The
            // `strap_lines` option is the only style delta — off-state
            // byte-identical to the heavy-grout render (see the tess-core
            // entry's contract); the E2 consolidation replaced the
            // strap-lines/marks-insets entry pair with this one call.
            tess_core::svg::render_svg_with_options(
                &result.tiles,
                &region,
                a.mode,
                tess_core::svg::RenderOptions {
                    walls: &walls,
                    highlight_supertiles: a.highlight_supertiles,
                    mirror: a.mirror,
                    overlay: overlay.as_ref(),
                    orbits: orbits.as_deref(),
                    toggles: aperiodic,
                    marks: marks.as_deref(),
                    insets: insets.as_deref(),
                    strap_lines: a.strap_lines,
                    ..Default::default()
                },
            ),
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

fn explore(args: &[String]) -> Result<(), String> {
    let a = parse_explore(args)?;
    let registry = tess_tilings::registry();
    let tiling = registry
        .get(&a.tiling)
        .ok_or_else(|| format!("unknown tiling: {}", a.tiling))?;
    let outcome = tess_tilings::sweep::run_sweep(tiling, &tess_tilings::sweep::REGION);

    let json = tess_tilings::sweep::leaderboard_json(&outcome);
    let csv_text = tess_tilings::sweep::leaderboard_csv(&outcome);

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
        let (written, skipped) = tess_tilings::sweep::write_gallery(&outcome, dir, a.top_k)?;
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

/// `tess-tui theta` — run the whole-search θ-search (the two contact
/// substrates plus both hankin freedom axes: two-point and motif-θ) and
/// emit the `theta-search-leaderboard/v2` document to stdout (or
/// `--out PATH`). Modeled on `explore`; byte-deterministic across runs.
/// The document build is the library function
/// `tess_tilings::theta_search::v2_document` (review 2026-12-12 T-8:
/// promoted out of the TUI so the UI and the engine-output-contract
/// tests — tess-tilings' `tests/engine_output_contract.rs` — call one
/// library function; the emission path is
/// `run_search` → `run_refinement` → `leaderboard_json_v2_with`, the
/// landed V2_BUNDLE probe call order).
fn theta(args: &[String]) -> Result<(), String> {
    let a = parse_theta(args)?;
    let (json, refined_n) = tess_tilings::theta_search::v2_document();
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
mod tests_shared;

#[cfg(test)]
mod tests_explore;

#[cfg(test)]
mod tests_explore_contract;

#[cfg(test)]
mod tests_theta_contract;

#[cfg(test)]
mod tests_export_contract;

#[cfg(test)]
mod tests;
