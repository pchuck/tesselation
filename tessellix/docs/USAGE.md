# Usage: TUI, CLI, and GUI

The full walkthrough of both front ends. For build commands and a quickstart see the [README](../README.md); the `export` flag table lives there too.

## TUI / CLI

`cargo run -p tess-tui` starts the terminal UI: a two-mode browser with a
**Browse** mode (category tabs + card grid) and a full-screen **Render**
mode with back navigation. With arguments it acts as a CLI:

```sh
cargo run -p tess-tui -- list
cargo run -p tess-tui -- export --tiling truncated-hexagonal \
    --width 1200 --height 900 --scale 2.0 --rotation 0 \
    --mode proto --out tiling.svg
```

`export` options:

| flag | default | meaning |
|---|---|---|
| `--tiling ID` | — (required) | tiling id, see `list` |
| `--abs CARD_ID` | — | absolute-geometry card render route (alternative to `--tiling`): renders a card from the separate absolute-card registry via `render_svg_abs` — registry: `sphere-33` (spherical chamber: 24 arc-bounded tiles, 72 true face arcs, zero polyline walls, plus the 36-arc true-arc wire) and `hyp-45` (hyperbolic {4,5} patch — Dunham-BFS replication at depth budget 5: 257 quad tiles (1028 face arcs, per-tile area 2pi/5) plus a 692-arc wire whose four true DIAMETER edges render as single straight chords; the join is uncapped hyperbolic miters, plan-only); both rendered at the card's exact analytic wire bbox with the fixed deterministic default palette (two-tone chamber coloring, `ABS_DEFAULT_PAINT` — no paint flag ships). The route carries only `--out`: combining `--abs` with any tiling-export flag (including `--tiling`) is a named parse refusal, and an unknown card id is a named render-time error listing the registry. The decoration join (miter arms, offset arcs) is computed and battery-verified in the render plan but its render path is L4, so the SVG emits faces + wire only |
| `--width` / `--height` | 1200 / 800 | SVG canvas size in px |
| `--scale` | the tiling's declared scale | uniform scale; explicit `--scale` wins (1.0 → ~20 world units tall) |
| `--rotation` | 0 | rotation in degrees |
| `--center X,Y` | origin | center the view at world (X, Y) — finite values |
| `--param ID=VALUE` | — (optional) | override a tiling parameter for this run (see `list` for the parameter's id/type); repeatable |
| `--mode` | pattern | `single` \| `pattern` \| `proto` \| `gray` \| `pattern-gray` \| `shape` \| `role` \| `metatile` \| `orientation` \| `level` \| `orbit` |
| `--strapwork DEG` | off | overlay the Hankin PIC strapwork walls at contact angle DEG (measured from each tile edge) on any tiling — layer mode of the polygons-in-contact engine (`tess-core::strapwork`) |
| `--deform NAME PARAMS…` | off | Islamic parquet deformation (diss. §3.4.1): the contact angle varies as a function of point; NAME is `linear` (`linear a b x0 x1` — ramp along x: a at x0 → b at x1), `radial` (`radial a b cx cy r0 r1` — ramp along distance from centre (cx, cy): a at r0 → b at r1) or `sine` (`sine mid amp k` — oscillation along x: mid + amp·sin(k·x)); mutually exclusive with `--strapwork` |
| `--decoration STYLE` | off | over the strapwork walls (`--strapwork` or `--deform`, one required), render a Kaplan §3.7 ornamentation style — `fill` \| `outline` \| `interlace` \| `outline-interlace`; `--mode` is ignored under `--decoration`. See [rendering.md](rendering.md) |
| `--band-w W` | 0.1 | band width in world units for the decoration / bands layer (requires `--decoration` or `--strapwork-bands`); under `--decoration` it is the fixed documented default, under `--strapwork-bands` an explicit W wins and the absent default is the base-edge proportion (0.16 × the edge graph's mean base-edge length — bands v8; ribbon width tracks the pattern's own edge scale, `bands_default_band_w`) |
| `--medallion-weave` | off | medallion third layer (requires `--strapwork DEG`, mutually exclusive with `--deform`): fuse the tiling's own medallion record layer into the strapwork wall map — the hull-face seeds stop firing generic contact rays and the record's chords take over at the same contact midpoints; tilings without a medallion layer render byte-identically. See [medallion-third-layer-design.md](medallion-third-layer-design.md) |
| `--motif NAME` | off | §22e motif record layer (requires `--strapwork DEG`, mutually exclusive with `--medallion-weave`, refused with `--deform` and `--dual-overlay`): fuse the motif's monster medallion figure at every tiling vertex into the strapwork wall map — `22e` places the `{16/8}` hexadecagon monster on `ammann-beenker` and the `{10/2}` decagon monster on `penrose`, inflated so the medallions meet at the tile-edge midpoints, and `aa` adds the Kepler Aa five-overlap rosette (diss 3.10.2) as a figure-only chord layer on `penrose` — outline/figure-chords decoration only (fill and interlace styles are named refusals); unknown motif names and non-carrier tilings are named refusals |
| `--interstitial-weave VALUE` | off | declared interstitial secondary layer (islamic expansion, phase 1): the operator-chosen figure on the interstice tiles of the composition card that declares one (currently `dodecagon-hexagram-honeycomb` and `girih-quasiperiodic`; non-carrier tilings are named refusals), fused into the same medallion layer as the primary record — VALUE is `plain:<deg>` (the generic contact-wall layer re-fired at `deg` on the interstice tiles only; `deg` equal to the `--strapwork` angle is a named refusal — it re-derives the implicit interstice layer byte-for-byte) or `star:<deg>` (the 6-point Hankin star in every interstice hexagon at contact angle `deg`); the figure is chosen by this flag, never inferred from the wall map (requires `--medallion-weave` and `--strapwork DEG`, mutually exclusive with `--motif`, refused with `--deform` and `--dual-overlay`) |
| `--construction-lines` | off | construction-line render (islamic expansion, phase 2): drop the generic δ-ray wall layer entirely and emit the medallion record chords as their full supporting lines clipped to the view bbox, restricted to the orientation-class set of `--construction-classes` — the resulting wall map is δ-free, so the render requires `--strapwork DEG` as the family gate only, and DEG does not change the construction geometry (never a hidden no-op: this is documented behavior). The class set must avoid the three forbidden consecutive 15°-class triples — 165°/0°/15°, 45°/60°/75° and 105°/120°/135° (class indices 11/0/1, 3/4/5, 7/8/9) — three-line concurrences the interlace gate's not2 clause refuses; the default set {0°, 60°, 120°} (the axis grid) is measured clean on the full default view (12,520 walls, every core vertex a clean deg-4 Joint, parity ok). An all-empty class set — every class in the set carrying no canonical line on the carrier (the carrier's effective alphabet is derived from the actual canonical-line data; e.g. 30°/90°/150° carry none on this card) — is a render-time named refusal (the error names the empty classes and the carrier's effective alphabet), never a blank page with exit 0; mixed sets (>= 1 on-arrangement class) keep rendering byte-identically, off-arrangement classes are harmless filters. Carrier: `dodecagon-hexagram-honeycomb` only (other tilings are named refusals), mutually exclusive with `--medallion-weave`, `--motif` and `--interstitial-weave` (the four flags are alternative readings of one medallion layer), refused with `--deform` and `--dual-overlay` |
| `--construction-classes DEGREES` | 0,60,120 | orientation-class set of the `--construction-lines` render: a comma-separated list of degrees, each a multiple of 15 in [0, 180) — class `k` at `15k°` (e.g. the default `0,60,120`, the axis grid); duplicates are named refusals, and a set containing any forbidden consecutive triple (see `--construction-lines`) is a named parse refusal — drop one class of the triple (requires `--construction-lines`) |
| `--highlight-supertiles` | off | outline supertile-member tiles (substitution level > 0) at 2× the tile-border stroke, so the substitution hierarchy reads as heavier grout — a byte-for-byte no-op on flat tilings (all level 0). Mutually exclusive with `--decoration` (the decoration replaces the tiling render) |
| `--mirror` | off | mirror-image (enantiomorph) export: every emitted tile vertex and strapwork wall endpoint is reflected about the frame center (x → 2·cx − x, y unchanged) before path stringification — the pattern mirrored, never an SVG transform. Composes with `--strapwork` / `--deform` / `--medallion-weave` / `--highlight-supertiles`. Mutually exclusive with `--decoration` (the decoration replaces the tiling render) |
| `--dual-overlay` | off | render the card and its centroid dual as two named groups in one frame — `<g id="primal">` (the primal tiles) followed by `<g id="dual">` (the centroid-dual tiles), sharing the scaffolding (paper, y-flip, background). The strapwork walls are emitted once, after both groups. Available for the 31 LatticeTiling cards (the Laves, dual-and-regular set) and all 81 isohedral cards (the dual geometry built per call at the card's resolved shape parameters); non-lattice cards and degenerate duals are named refusals. Composes with `--strapwork` / `--deform` / `--mirror` / `--highlight-supertiles`. Mutually exclusive with `--decoration` (the decoration replaces the tiling render); rejected with `--medallion-weave` (the weave fuses the medallion layer into the wall map, which the two-group overlay does not support). Self-dual `square` is a render-level note, not an error |
| `--symmetry-overlay` | off | overlay the certified wallpaper-group symmetry elements of a periodic tiling — the unit cell (gold outline), rotation centers (rose circles with `fold` spokes), mirror lines (solid green) and glide axes (dashed cyan) — as a `<g data-symmetry-overlay="true">` block after the strapwork walls. A byte-for-byte no-op on aperiodic (non-periodic) tilings; for the p1 group only the unit cell is emitted (no point-group elements). Mutually exclusive with `--decoration` (the decoration replaces the tiling render) |
| `--vertex-orbits` | off | dot the two vertex-figure-class orbits of the emitted tiles (the semicolon pair a 2-uniform card declares in its vertex configuration): every tile vertex whose incident tiles close a full turn is grouped by its cyclic vertex figure (e.g. `3.3.3.3.3.3` vs `3.3.6.6`) and painted as small filled circles — orbit 0 pink `rgb(236,72,153)`, orbit 1 lime `rgb(163,230,53)` — inside a `<g data-vertex-orbits="true">` block after the symmetry overlay (or the walls). Pure geometry: derived from the emitted tiles alone, so it works on aperiodic cards too. Byte-for-byte no-op when off (and when no complete vertex exists). Composes with `--strapwork` / `--deform` / `--mirror` / `--highlight-supertiles` / `--symmetry-overlay`. Mutually exclusive with `--decoration` (the decoration replaces the tiling render) and `--dual-overlay` (the dual frame's vertices are the primal's face centers) |
| `--highlight-reflected` | off | fill reflected tiles in a lightened accent of their own mode color (`paint::reflected_accent`: blended ≈55% toward white, so every class of the ramp stays distinguishable inside the highlighted subset). The hat card emits one reflected hat per cluster (the H1 role), so its view highlights genuinely flipped hats; turtle and spectre bake their substitution's reflection into the level placements, so the flag first moves pixels combined with `--mirror` (which flips tile chirality, making the lightened H1 hats the mirrored ones). Byte-for-byte no-op when off. Composes with `--strapwork` / `--deform` / `--mirror` / `--dual-overlay` / `--symmetry-overlay`. Mutually exclusive with `--decoration` (the decoration replaces the tiling render) |
| `--large-tile-outline` | off | outline the large tile of an aperiodic family card — hat and spectre are monohedral (every tile outlined), the turtle card outlines its turtle cells (not the Mystic Sigma's companion hat) — in vivid orange `rgb(255,122,26)` at 2× the tile-border stroke weight, inside a `<g data-large-tile-outline="true">` group appended after the border group(s) and before the wall pass. A byte-for-byte no-op on cards without an aperiodic family tag. Mutually exclusive with `--decoration` (the decoration replaces the tiling render) |
| `--tile-marks` | off | per-tile identity overlay for the isohedral (IH) cards — the "copies map": every emitted copy gets an aspect-class glyph (a star of `aspect + 1` rays centred on the tile, spoke 0 along the copy's own aspect x-axis, colored per aspect class) and one arrow per edge pointing toward the copy across that edge, colored by the edge's orbit with a barb that swings left or right by whether the pairing preserves or reverses orientation (`data-mark`/`data-aspect`/`data-edge`/`data-pair`/`data-reversed` attributes carry the census). Every number comes from the same pinned type record the generator ran on (`adj` / `sid` / `ori`), placed on the emitted polygons, inside a `<g data-tile-marks="true">` group after the strapwork walls and before the symmetry overlay. A byte-for-byte no-op on non-isohedral cards (they carry no copy-identity model) and when off. Mutually exclusive with `--decoration` (the decoration replaces the tiling render) and `--dual-overlay` (the marks name the copies of one single-tiling render) |
| `--prototile-insets` | off | prototile-inset overlay for the 17 shaped Nonperiodic cards — inside each parent tile, the outlines of the substitution children the card's own `children()`/child-table encodes, drawn at child scale in the parent's own frame (the substitution dissection, not the tiling itself), in violet `rgb(139,92,246)` at 0.6× the base tile-border stroke weight, as one marked group `<g data-prototile-insets="true">` appended after the tile-marks group; each child path carries `data-parent` (the parent tile index — on the girih card, the parent large-tile slot 0..10) and `data-proto` (the child's prototile class). The 4 degenerate cards (domino, period-doubling, period-tripling, thue-morse) and every card without a shaped dissection emit nothing, so the flag is a byte-for-byte no-op when off and on every non-shape card. Mutually exclusive with `--decoration` (the decoration replaces the tiling render) and `--dual-overlay` (the two-group overlay render would silently drop the insets) |
| `--strap-lines` | off | the strap-line render style (user ruling 2026-12-04, "pure strap lines, classic hankin"): the face boundaries are stroked as THIN pen lines — the base tile-border stroke (`0.004·min(w, h)`, floored `0.001`) scaled by 0.3, ink unchanged (the border tone) — instead of the heavy grout border, with the fills exactly as `--mode` picks them (the active color mode's own law, untouched; the supertile-heavy and large-tile accents thin proportionally with the base). The raster surfaces are already the thin-line form of the boundary network (one-cell grout hairlines), so the style is a vector-path stroke law. Composes with the overlay flags that ride the single-tiling render (`--tile-marks`, `--prototile-insets`, `--symmetry-overlay`, `--vertex-orbits`, `--highlight-reflected`, `--large-tile-outline`, `--mirror`, `--highlight-supertiles`, `--strapwork`); mutually exclusive with the renders that replace the tiling render (`--decoration`, `--strapwork-bands`) and with `--dual-overlay` (the two-group overlay render would silently drop the style). A byte-for-byte no-op when off |
| `--strapwork-bands` | off | the islamic-scoped strapwork mode (bands v5): a self-contained decoration render that draws the displayed tiling's OWN BASE POLYGON EDGES as THICK RIBBONS — the edge graph (every unique tile edge, shared edges deduplicated, the view rim kept; `edge_walls`), NOT the derived Hankin contact wall map (the round-4 visual ruling: the straps follow the base polygons). δ-FREE: `--strapwork DEG` is not required; when both flags are given the bands win on the edge walls and δ drives only the construction-line layer (the bands render is byte-identical with or without δ). Two regimes, decided by the WEAVE CENSUS (v6 — a census, never a gate refusal; the plan splits the walls at interior proper crossings first, so mid-segment X pass-throughs are map vertices censused in BOTH regimes): full interlace (over/under breaks at every X pass-through the geometry allows — transversal and well-conditioned; over/under from the alternation parity solved per crossing COMPONENT, a contradictory component taking the deterministic polar-angle fallback, the greater polar angle over) where the map weaves (≥ 1 break generated), flat bands (no woven crossings — every crossing tangential or the map crossing-free; censused pass-throughs the break geometry refuses ride the continuous rider) where it does not. Vertex treatment (v5 D1 — zero orphan stroke tips over the registry): T-ends (open strand ends strictly inside a foreign band fill) trim FLUSH UNDER the host — the stub's sides truncate at the first union-exit crossing walking inward from the foot (the first host-border crossing outside the whole host union), the host band stays unbroken, nothing protrudes (the trim re-verifies against the rebuilt geometry to a fixpoint, bounded); corners stay mitred; ends no host covers keep the square butt cap; the verdict annotated honestly rides two channels — on stderr as the source-tagged note ("edge bands (base polygon edges) — interlace / flat (no woven crossings), S strands · W woven crossings · F flush joins · C caps", plus " · N polar-fallback crossings" when a contradictory component fell back and " · N crossings drawn continuous (no break geometry)" when the census counts pass-throughs the break geometry refuses) and as the regime-only SVG comment ("interlace bands — …" / "flat bands — …", the same layering facts). NOT a face mosaic: the base tiling stays visible between the bands (the SVG export's paper shows through; the GUI canvas keeps its base layer underneath). Scoped to the islamic-family substrate ids — 67 of the 69 accept; the two built-in-strapwork reproduction panels (`girih-w85`, `girih-star-cross`) refuse with a named message (bands v7 ruling: their interlace is emitted as ink tiles by the card's own implementation, so the bands render would only clutter the built-in drawing — the pane toggle is withheld there too); mutually exclusive with `--decoration` (both select a decoration render; this one fixes the bands style) and with every overlay flag that keys off the tiling render. Band width: `--band-w` when given, else the base-edge default (0.16 × the edge graph's mean base-edge length — bands v8; dense patterns get proportionally narrower ribbons); an invalid band width fails honestly (no SVG, exit 1) |
| `--palette MODE` | classic | role→color taxonomy of the `--strapwork-bands` render — the strand-class recolour law (`svg::band_paint_rgb`): `classic` is the shipped rule (strand class 0 = ochre, class 1 = lapis, higher classes = bone; the common single-weave map is ONE class, so the whole weave reads as the uniform ochre W85 strap), `invert` swaps the two class arms (the swap is exact per strand — on a single-component map the one live arm simply reads lapis instead of ochre), `mono-ochre` collapses every class to ochre (flat-strap reading; byte-identical to `classic` on a single-class map); `--decoration` renders keep their per-style face scheme (the palette never reaches them); non-`classic` modes require `--strapwork-bands` (they recolour only the bands' strands; `classic` is the shipped default everywhere else, and the flag's absence is `classic`), unknown mode names are named parse errors |
| `--two-point-theta DEG` | 45 (the registered classic) | the two-point θ_e contact-angle freedom on the two-point carriers (`hankin-square-two-point`, `hankin-hex-two-point`): the card's hankin cells are rebuilt through the landed θ-search two-point engine (`theta_search::two_point_cells`) at θ_e = DEG (absolute engine angle in degrees) before the render — the same cell freedom the θ-search v2 leaderboard's `two_point` axis ranks; engine-infeasible freedom points and non-carrier tilings are named render refusals. Absent `--two-point-delta` defaults to the registered classic δ = 0.5 (the `--scale` defaulting rule). Refused with `--deform` |
| `--two-point-delta FRAC` | 0.5 (the registered classic) | the two-point split-δ freedom as a fraction of the carrier's class-0 edge length in [0.0, 1.0] (the engine range; the v2 search grid is [0.0, 0.5]; δ = 0 is the one-point midpoint regime): the cells are rebuilt at δ_frac = FRAC through the same engine as `--two-point-theta`, and the value matches the v2 leaderboard's `delta_frac` semantics. Absent `--two-point-theta` defaults to the registered classic θ_e = 45°. Refused with `--deform` |
| `--motif-offset LIST` | off | per-class motif-angle offsets in degrees, comma-separated (e.g. `10,-5,0`), on the motif-θ carriers (`hankin-4-8-8-motifs`, 2 classes; `hankin-3-12-12`, 3 classes): each class's classic motif angle is shifted by its offset and the cells are rebuilt through the motif-path engine (`theta_search::motif_offset_cells`) — the same cell freedom the θ-search v2 leaderboard's `motif_theta` axis ranks; the list must carry exactly one offset per tile class (a class-count mismatch is a named refusal), non-carrier tilings are named refusals. **One id, two engine routes (documented, never silently unified):** a bare `hankin-3-12-12` export renders the registered single-point-engine bake, while a `--motif-offset` render of the same id — even at all-zero offsets — re-runs the motif-path engine over the canonical Kaplan reading; the route never rewrites the registered bake (unifying the engines would move existing card bytes). Measured at the all-zero assignment the two routes encode one partition (same 21-cell census, same pairing seeds, ≤ 2 ulp apart) and the renders are byte-identical there; non-zero offsets render partitions the registered bake cannot express. On `hankin-4-8-8-motifs` the all-zero list IS the classic assignment bit-for-bit. Refused with `--deform`, `--medallion-weave`, `--motif`, `--interstitial-weave` |
| `--out`, `-o` | tessellix.svg | output SVG file |

`explore` options:

| flag | default | meaning |
|---|---|---|
| `--tiling ID` | — (required) | tiling id, see `list` (any registered substrate — the δ axis is the meaningful axis for lattice substrates) |
| `--out PATH` | stdout | write the leaderboard JSON to PATH instead of printing it |
| `--csv PATH` | off | write a flat CSV variant of the leaderboard (one row per candidate; null cells for the non-applicable axis) |
| `--gallery DIR` | off | write one SVG per top-`--top-k` ranked row per axis into DIR (refused rows skipped, with a printed count) |
| `--top-k N` | 10 | gallery rows per axis; must be ≥ 1 (0 and non-numeric values are named parse errors) |

**explore** — `tess-tui explore --tiling ID` (M170) runs a deterministic sweep over one substrate — the `pic-explorer` — with no RNG, no time, and no filesystem access in the sweep itself (registry, region and scoring are all built in-memory), and writes nothing unless asked:

- the **δ axis** scores every candidate contact angle over the 17-point base grid (multiples of 5° from 5° to 85°) plus the exact validated envelope points for envelope-bearing substrates (e.g. the 90° square point, added by refinement);
- the **θ axis** (`islamic` feature, only the two classic hankin substrates `hankin-4-8-8-motifs` and `hankin-3-12-12`) scores per-substrate motif-angle offsets ∈ {−15°, …, +15°} — one offset applied to every class's classic motif angle (7 rows per substrate).

Every candidate is scored and recorded, including open-strand regimes — the M165 envelope is a closed-angle point set, not a requirement for rendering. A closed weave at a non-envelope δ (exits/corners/bad all zero) is recorded as a `closure_violation` finding, never silently dropped; refusals and incomplete partitions are named in `feasibility` (`refused: <reason>` / `incomplete_partition`), never hidden. The region is fixed at the M165 convention: 20×20 world units centered on the origin (±10). The score is deliberately not aesthetic — it separates closed weaves from open regimes, then ranks structural integrity, slivers and symmetry-invariance (weights stated in the module docs and in the JSON itself). Winners are candidates, not registry entries.

```sh
cargo run -p tess-tui -- explore --tiling square --top-k 3 --out leaderboard.json
```

Output is a `pic-explorer-leaderboard/v1` JSON document, byte-deterministic across runs (same bytes, two-run test): substrate, region, the sort contract (score ascending, ties by angle, refused sink with rank 0), both axes' score formulas, refused/violation counts, and one row per candidate — axis, substrate id, angle, rank, score, feasibility, and the feature-vector groups: δ rows carry `validity` (core vertices / exit / corner / bad / straight2 / joint), `wall_map` (degree histogram, strand count, face count, min face area), `geometry` (total wall length, strap density, crossings, min crossing angle, crossing density) and `symmetry` (translation / mirror / rotation invariance + fold note); θ rows carry `motifs`, `partition_complete`, `max_partition_error`, `n_cells`, `min_face_area`, `total_area`, `symmetry` and `feasibility_reason`. Lower score is better. The `--csv` variant flattens the same rows into one column-per-field row each; the `--gallery` SVGs are named `<substrate>-d<δ>-r<rank>.svg` / `<substrate>-t<offset>-r<rank>.svg` — δ rows via the decoration-first gallery (fill → interlace → outline-interlace → outline, band 0.1, plain-wall fallback), θ rows via cells-as-tiles. Field-by-field schema: the M170 entry in [CHANGELOG](history/CHANGELOG.md).

`theta` options:

| flag | default | meaning |
|---|---|---|
| `--out PATH` | stdout | write the v2 leaderboard JSON to PATH instead of printing it |

**theta** — `tess-tui theta` runs the whole underdetermined-θ search (the landed `theta-search` module, the `24e` tool) in one deterministic pass — no RNG, no time, no filesystem in the search itself — and emits its v2 leaderboard. The fixed probe covers every freedom axis the module searches: the contact δ axis over the two banked contact substrates (`square`, `truncated-square`), the two-point axis over `hankin-square-two-point` / `hankin-hex-two-point` (θ_e ∈ {30°, 35°, …, 60°} × δ_frac ∈ {0.0, 0.1, …, 0.5}), and the motif-θ axis over `hankin-4-8-8-motifs` / `hankin-3-12-12` (per-class offsets drawn from {−10°, −5°, 0°, 5°, 10°}). The subcommand takes no search-shaping flags — the banked document covers the whole search — and reuses the landed caller-computed emission path (`run_search` → `run_refinement` → `leaderboard_json_v2_with`), the exact probe call order of the banked artifact.

```sh
cargo run -p tess-tui -- theta --out leaderboard-v2.json
```

Output is a `theta-search-leaderboard/v2` JSON document, byte-deterministic across runs (same bytes, two-run test): region, per-axis substrate lists and sort contracts (score ascending with the documented tie-breaks, refused sink at rank 0), the contact and cell score formulas, the refinement envelope trace, the freedom-space summary, the refused count, the raw per-axis rows (`contact_rows`, `two_point_rows`, `motif_theta_rows`) and the `refined_rows` array carrying the continuous-refinement results — lower score is better; refused rows never compete. Field-by-field schema: the M255 entry in [CHANGELOG](history/CHANGELOG.md).

**Browse mode** — the tab bar lists the twelve display categories with card counts; below it a responsive card grid shows the active tab's
tilings as blocks with a half-block raster thumbnail, the tiling name (up to
two lines), a `group · lattice` line (wallpaper tilings), a short description
fragment, and `params: n` when the tiling has adjustable parameters. A
tiling can belong to more than one tab: its primary category (its family)
plus declared secondaries — the Wallpaper tab is one card per wallpaper
group (the group catalog; since M85 all 17 groups are represented), so it
opens with a catalog note reporting the completed catalog.
In the Wallpaper tab the cards are grouped under crystal-system section
headers (Oblique, Rectangular, Centered, Square, Hexagonal), ordered by
lattice kind then wallpaper group; all other tabs appear in registry order.
The twelfth tab, **Experimental**, is a staging tab for shipped cards whose
gallery placement is under review (since M254: `rosette-transform-penrose`);
it is a registry category, not to be confused with the TUI's trailing
`EXPERIMENTAL` pane (M253), which lists unregistered design configurations.
Keys: `Tab`/`Shift-Tab` or `1`–`9`/`0` switch tabs (per-tab cursor and
scroll position are remembered), `↑↓←→` or `hjkl` move the cursor (wraps),
`PgUp`/`PgDn` or the mouse wheel scroll the grid, `Enter`/`Space` open the
selected tiling in Render mode, `/` starts a search, `q` quits.

**EXPERIMENTAL pane** — trailing the twelve category tabs is a yellow
`EXPERIMENTAL (N)` pseudo-tab (N = the number of posted entries; one
further `Tab`/`Shift-Tab` stop, wrapping in both directions). The pane is
the review surface for original **unproven design configurations**, not a
registry view: its entries live in the shared curated table
`tess_core::experimental` (both front ends read it), and each entry is a
*decorated display configuration* of a registered base tiling — not a new
tiling. A single-column `[EXP] <id>` list (cursor `▶`, `PgUp`/`PgDn` or
the wheel scroll it) sits beside a detail card: a base-tiling thumbnail,
the title, `id · status`, the base tiling, the **exact `export` command**
that renders the decorated configuration, its provenance, an honest
**origin line** (what is the creative contribution vs inherited
machinery), and a note — everything yellow-bordered and `[EXP]`-marked.
Keys: `↑↓←→`/`hjkl` move the cursor (wraps), `Enter`/`Space` open the
*base tiling* in Render mode — the decorated rendering (strapwork bands,
weaves, interlace) is SVG-export-only, and the status line carries an
`[EXPERIMENTAL <id>]` marker while it is open; there `←`/`→` walk the
**entry list** and `Esc` returns to the pane (not to the registry grid).
`/` leaves the pane and searches the catalog; digits are ignored in the
pane (tab jumps are registry-only). The pane's cursor is its own — the
registry tabs' per-tab memory is never touched. With no entries posted the
pane shows its one honest contract line instead of a blank list.

**Search** — `/` opens a prompt in the status bar; the query filters
cards by name, id, and description (case-insensitive) across all tabs.
The tab bar shows per-tab match counts and the active tab jumps to the
first tab with a match. `Enter` opens the highlighted match, `Esc`
cancels, `Tab`/`1`–`9`/`0` still switch tabs, `Backspace` deletes.

**Render mode** — the selected tiling fills the whole terminal (one
character cell = one pixel, no chrome but the status bar):
` name [id] · group · tiles n │ esc back · ←/→ prev/next · hjkl pan ·
+/- zoom · c/d color cycle/reset · f/o/m aperiodic toggles · r reset ·
p params `. `←`/`→` walk to the
previous/next tiling in the current tab's order (the Browse grid cursor
follows), `hjkl` pan, `+`/`-` or the mouse wheel zoom, `c` cycles the
color mode and `d` resets it, `f`/`o` toggle the aperiodic canvas
overlays (reflected-hat highlight / large-tile outline) and `m` toggles
the isohedral tile-marks overlay (marks render in SVG exports; the
character-cell canvas deliberately ignores them), `r` resets the view,
`p` toggles a parameter overlay (when
the tiling has parameters) — while it is open, `←`/`→` step the parameter
under the cursor and `↑`/`↓` move the cursor. `Esc` or `b` returns to
Browse with the exact prior tab, cursor, and scroll position.

**Mouse** — in Browse: left-click a tab to switch, left-click a card to
select it and open Render, wheel to scroll the grid. In Render: wheel to
zoom. `Ctrl-C`/`Ctrl-Q` quit from any mode.

## Plane-filling tilings: taylor-socolar

`taylor-socolar` (M168) presents the paper's actual plane-filling CHT
closed form — `generate` serves the whole plane: every hexagon in the
query region is tiled and there is no patch boundary. M86 shipped the
paper's forced 529-hexagon patch (Fig. 18 of arXiv:1003.4279) as a
verbatim state table; M168 keeps the same rules and state table but
renders it as a plane-fill — the 529-site rhombus survives only as a
test-level reproduction anchor (closed form reproduces the patch
529/529, zero R1/R2/R3 violations on windows extending past it).

Verified at 1200×900 (proto mode; far-field runs byte-identical across identical invocations):

```sh
# center — the scale-1.0 frame (±13.3 x by ±10 y), 1781 tiles:
cargo run -p tess-tui -- export --tiling taylor-socolar \
    --width 1200 --height 900 --scale 1.0 --mode proto --out taylor-socolar.svg

# far-field — the frame (±33.3 x by ±25 y) extends well beyond the
# scale-1.0 patch extents (±29.45 by ±17.5); 25,779 of 64,969 tiles
# sit outside them, 64,969 tiles:
cargo run -p tess-tui -- export --tiling taylor-socolar \
    --width 1200 --height 900 --scale 0.4 --rotation 0 --mode proto --out far-field.svg

# far-field at 35 degrees of rotation — 64,819 tiles:
cargo run -p tess-tui -- export --tiling taylor-socolar \
    --width 1200 --height 900 --scale 0.4 --rotation 35 --mode proto --out far-field-rot.svg

# far-field centered at world (60, 0): the frame is translated exactly
# by (60, 0) — world x ∈ [26.67, 93.33] this run — 64,905 tiles:
cargo run -p tess-tui -- export --tiling taylor-socolar \
    --width 1200 --height 900 --scale 0.4 --center 60,0 --mode proto --out far-field-centered.svg

# CAP at the same world (60, 0) — the same frame, 1,016 tiles:
cargo run -p tess-tui -- export --tiling cap \
    --width 1200 --height 900 --scale 0.4 --center 60,0 --mode proto --out cap-far-field-centered.svg
```

`--center X,Y` centers the frame at world (X, Y) — the view is translated
exactly by (X, Y) while the frame size and scale are unchanged (finite
values; a malformed or non-finite value is refused with a named parse
error, no SVG written). The examples above are origin-centered (the
default); the last two put the same wide frame (scale 0.4 → world frame
±33.3 x by ±25 y) around world (60, 0) instead — a genuinely far-field
window, the patch no longer being near-centered in it. Verified:
taylor-socolar 64,905 tiles (vs 64,969 origin-centered) and CAP 1,016
tiles, all tokens finite, the background rect at x = 26.67 = 60 − 33.33.

**Finite patches beyond their domain.** `--center` translates the frame
exactly as for any tiling, but a finite patch does not intersect a window
far from it — `--center 500,500` on `wis-12-fold`, `golden-bee` or
`girih-decagon-patch` writes a rect-only SVG (a single background rect, zero
shapes, all tokens finite, exit 0, byte-identical across runs). At the rim
the frame catches a partial subset of the patch — `--center -14,0` → 15 of 26
tiles for wis-12-fold, `15,0` → 13 of 32 for golden-bee, and the nominal
`12,0` → 198 of 611 for girih-decagon-patch — still well-formed and
all-finite, never an error. Note the per-tiling edge: girih-decagon-patch's
patch spans ~±29.3 × ±30.7 world units, larger than the default 30×20 frame, so
its origin-centered rendering already shows 245 of 611 tiles; `--scale 0.05`
renders the full patch (26 / 32 / 611 tiles, no `MAX_TILES` trip).

Every view is subject to the tile budget: a view whose window would
exceed `MAX_TILES` (250,000 tiles, e.g. scale 0.15 at this canvas) is
refused — stderr `error: too many tiles for this view — zoom in`, exit 1,
no SVG written.

## GUI

`cargo run -p tess-gui` opens an egui window (1024×640, dark theme).
Like the TUI, it is a **two-mode browser** over the shared
`tess-core::browse` model: Browse fills the window with the card grid;
Render places its configurable controls in a fixed left margin beside
the canvas.

- **Browse mode** — the whole window is the card grid. A tab band
  (the twelve category tabs with card counts + a search field, one
  wrapping row) sits over a responsive card grid: the column count is
  computed from the window width (target card ~240 px, fully dynamic
  — no upper bound) and the cards stretch to fill. Card size is
  zoomable three ways: ctrl+wheel / trackpad pinch (continuous), the
  tab-band `−`/`+` buttons and the `+`/`−` keys (both step exactly one
  column per press, so every press visibly reflows the grid; the
  column-count label between the buttons resets the default size).
  The Wallpaper tab
  (one card per wallpaper group — the group catalog; since M85 all 17
  groups are represented) opens with a catalog note reporting the
  completed catalog. Cards show crystal-system section headers
  (Wallpaper tab), a lazily generated preview (rasterized at default parameters
  by the shared `tess-core::raster`, same palette/proto-fallback
  semantics as the TUI thumbnails, cached per (id, params, mode, size),
  generated for visible cards only), the bold name (up to two lines,
  broken at a word boundary), the `group · lattice` line, and a
  truncated description. Search filters name/id/description
  case-insensitively; the tab row shows per-tab match counts and the
  active tab jumps to the first tab with a match. Clicking a card
  opens Render mode; per-tab selection is remembered.
- **Thumbnail tiers** — a browse/pane card renders its preview from
  one of three tiers. L1 is the in-process per-card cache. L2 is the
  disk store in `previews/` (or `$TESS_PREVIEWS_DIR`): a
  `tess-tui warm`-produced canonical raster per (id, params key,
  preview mode), from which any card size is downscaled in-process —
  an L2 hit needs no tiling generation at all. L3 is live
  generation. Both the TUI and the GUI try L2 on a card miss and
  fall back to live generation on any failure (absent, stale, or
  corrupt store entry; non-default parameters or a user color-mode
  override always miss L2 by design and generate live). The GUI
  additionally self-heals the store: on a default-mode miss its
  worker pool renders the canonical after serving the live fallback
  and stores it — cap-gated by the same per-card wall-time cap as
  `warm`, and default-mode rows only, so a `warm` run always sees
  the healed rows as valid hits and prunes only true orphans. The
  EXPERIMENTAL pane stays synchronous: it reads L2 but never
  self-heals (its preview must not block on a tens-of-seconds
  render). `tess-tui warm [--force] [--only ID] [--cap-secs S]
  [--json]` renders/refreshes the store for every registry
  tiling's default card (default parameters, default color mode's
  preview mode), skipping cards the store already validates,
  excluding any card whose render exceeds the per-card cap (default
  30 s; `--cap-secs S` raises it on a quiet box to include the
  known load-capped cards) — excluded cards are listed, never
  stored — and printing a per-card table plus summary (or one JSON
  document with `--json`). A full-registry `warm` pass also prunes
  stale-key files left behind by a render-law change (the `hex8`
  filename segment folds the paint/raster/store render law in, so an
  older-law file is never found and never served); the `--only ID`
  path skips the prune, since an incomplete expected set would
  delete other cards' files.
  The store is written by `warm` and the GUI's worker-pool self-heal
  (the warm-only writer rule of phase 1 no longer holds).
- **EXPERIMENTAL pane** — a yellow `EXPERIMENTAL (N)` pill trails the
  tab band (N = the posted-entry count; `Tab`/`Shift-Tab` walk the band
  through it, wrapping both ways — the TUI parity). It replaces the card
  grid with the same curated surface the TUI pane shows: a single-column
  entry list (`▶ [EXP] <id> — <title>`, the wheel scrolls it) and a detail
  card with a lazy base-tiling preview (rasterized at the pane's own
  cache size — pane entries never rasterize into the card grid), title,
  `id:`, `status:`, base tiling, the exact `export` command line in
  monospace, provenance, the origin line, the note, and the caption that
  the decorated render is SVG-export-only. `↑↓←→`/`hjkl` move the cursor
  (wraps); `Enter`/`Space` open the *base tiling* in Render mode, where
  the top strip marks the entry with a yellow `[EXPERIMENTAL <id>]` label
  and `◀`/`▶` walk the **entry list**; `Esc` returns to the pane, and
  `/` leaves the pane and focuses the search field. Digits stay
  registry-only. A registry pill click returns to the grid with that
  tab's remembered selection — even when the pane's Enter had moved the
  selection onto another tab's tiling.
- **Render mode** — the canvas fills the area beside a fixed left
  control pane (when shown) to the window edges (drag to pan, scroll to
  zoom anchored at the cursor). A single-row top navigation strip offers,
  left to right: `← back`, `◀`/`▶` prev/next (walking the current tab's
  order, wrapping), the zoom cluster (`−` / live zoom-percentage / `+`,
  where clicking the percentage resets 100%), the `Left Pane` toggle,
  and the bold set identifier centered in the remaining span. The window
  title already names the app (no redundant "tessellix" heading). The `+`/`−` keys zoom by the same step
  around the canvas center (so zoom works without wheel/pinch gestures,
  which some desktops strip). The `Left Pane` toggle shows/hides the
  whole left pane (open by default on entry); when hidden, the canvas
  fills the window below the top strip. The left pane holds the
  use-configurable controls: the tiling parameter editors (scale /
  rotation, and bounded θ/angle sliders when the card declares them,
  plus the substitution depth stepper where declared), the
  capability-gated display toggles (`strapwork bands` plus `large-tile
  outline`, `highlight reflected`, `tile marks`, `prototile insets`
  where applicable — mirroring the export-side flags on the canvas), the
  color-mode drop-down (single / pattern / proto / gray / pattern-gray /
  shape / role / metatile / orientation / level / orbit), and the view
  center field + `⌖ set` (the GUI twin of `--center`). Below View, the
  **Reset** section holds the `Reset All` button: it resets everything on
  the current card back to defaults — pan and zoom, every declared
  parameter (scale, rotation, θ/angle, substitution depth, ...), the
  color mode, the display toggles, and the center field. Below those, the
  **Set Details** section: the symmetry readout (wallpaper
  group, lattice kind, basis vectors, notes) and the card metadata
  (prototiles, tile set, vertex config, source, doc path, parameter
  count, Islamic family block); the section headers are bold and slightly
  larger, the subtitle names are bold, and each value shares its name's
  line when the pair fits (otherwise the value drops below the label) —
  the readout is cached per tiling + parameter values and refreshed
  through a tiny fixed probe region, so panel rendering never triggers
  view-sized tile generation. The `About` button is pinned at the bottom
  edge of the left pane, below Set Details. **Escape** and `← back` both return to
  Browse exactly as left (same tab + selection). The tiling is
  regenerated for the current viewport on every frame; if the view
  would exceed the tile budget (250 000 tiles), a "too many tiles for
  this view — zoom in" message is shown instead.
---

*[Documentation index](INDEX.md)*
