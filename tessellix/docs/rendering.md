# Rendering star patterns: strapwork and decoration styles

Two rendering layers on top of the tilings (`--strapwork` and
`--decoration`, both built on the polygons-in-contact engine in
`tess-core::strapwork` — the walls are the star patterns' strapwork),
plus an optional **medallion third layer** (`--medallion-weave`,
below). This is the single source for the surface; the README summarizes it.

## Walls layer

`--strapwork DEG` overlays the Hankin PIC strapwork walls on **any** tiling
(plain SVG export — not a separate render mode). At each tile-edge
midpoint a symmetric pair of rays enters each neighbouring tile at the
contact angle δ, measured from the edge. The rays run to their tile boundary,
are split at every crossing, and are re-collected as distinct walls.

- Small δ packs the rays tight along the edges (tight stars).
- Large δ pushes the rays deep into the tiles (open crosses).
- Classic angles close the weave: 45° on square hosts, 60° on hexagonal
  hosts.

Worked example (verified):

```sh
cargo run -p tess-tui -- export --tiling hexagon --width 1200 --height 900 \
    --strapwork 60 --out hexagon-walls-60.svg
```

237 tiles, 4266 `<line>` elements, 0 `data-deco` attributes, 0 NaN.

## Decoration styles

`--decoration STYLE` + `--band-w W` (band width in world units, default 0.1)
brings the four Kaplan §3.7 ornamentation styles over the walls:

- **fill** (§3.7.1) — two-colour the wall-map faces (bipartite); needs an
  Eulerian wall map (2- and 4-valent vertices only).
- **outline** (§3.7.2) — thicken each wall to an equidistant band, mitered
  joins at `l = d / sin(θ/2)`, bevel fallback for near-degenerate θ.
- **interlace** (§3.7.3) — filled bands with over/under at every crossing,
  decided by strand-parity alternation (proven translation-invariant by
  torus folds).
- **outline-interlace** (§3.7.4) — outline drawn over the interlaced
  rendering.

`--decoration` **requires `--strapwork` or `--deform`**; the decoration paints paper +
pattern, so **`--mode` is ignored** (verified: identical output with
`--mode single`, `--mode pattern`, `--mode proto`). Gates run on vertices
strictly inside the view (window-rim artefacts are kept outside by the view
region's hairline inset — `region.padding(-1e-9)` — so only genuine openings
fail), and failures are honest errors naming the actual regime
rather than rendering a broken pattern.

The fill gate above is the STRICT one, and so are outline / interlace /
outline-interlace. `--strapwork-bands` (the islamic-scoped band render —
[USAGE.md](USAGE.md)) is a different pipeline entirely: the BANDS entry
(`plan_decoration_bands`, bands v5) draws the displayed tiling's OWN BASE
POLYGON EDGES — the edge graph (`edge_walls`: every unique tile edge,
shared edges deduplicated on the 1e-6 grid, the view rim kept; the
round-4 visual ruling replaced the pre-v4 wall-map source, and with it
the δ coupling: the bands no longer need `--strapwork`, and a δ given
beside them drives only the construction-line layer) — as **thick
ribbons**, not a face mosaic: the base tiling stays visible between the
bands (the SVG export's paper shows through; the GUI canvas keeps its
base layer underneath). Two honest regimes, decided by the WEAVE CENSUS
(v6 — a census, never a gate refusal): before the map is built the plan
SPLITs the walls at their interior proper crossings, so a mid-segment
X pass-through becomes a map vertex the census sees in BOTH regimes
(the round-5 defect #2 — raw stroke overdraw at flat-regime crossings —
is fixed at the root: the census could never see a crossing that was
not a vertex). T-contacts and parallel overlaps are not pass-throughs —
they stay the vertex treatment's territory.

- **full interlace** — the map WEAVES: at least one X pass-through (a
  4-valent straight-pair vertex crossed by exactly two distinct strand
  passes) generated an over/under break (where the geometry allows —
  transversal and well-conditioned, the same `break_at` geometry
  `--decoration interlace` uses). The over/under comes from the
  alternation parity (`parity_seeds` law), solved per crossing
  COMPONENT; a contradictory component takes the deterministic
  polar-angle fallback instead of refusing the whole weave (the greater
  polar angle over, exact ties to the lower strand index — the count
  rides the verdict as "· N polar-fallback crossings"). Annotated
  `interlace bands — N strands · N woven crossings · N flush joins ·
  N caps` on the SVG comment channel;
- **flat bands** — the map carries NO woven crossings (every crossing
  tangential, or the map crossing-free — the common edge-graph case:
  T-junctions and odd junctions are the vertex treatment's territory,
  not crossings): the bands render as flat ribbons (side lines + band
  fills, NO breaks). A censused pass-through whose break geometry
  refuses (tangential strip, degenerate patch) keeps its census count
  and rides the verdict as "· N crossings drawn continuous (no break
  geometry)" — the flat verdict never claims "no crossings" while
  crossings exist. Annotated `flat bands — N strands · 0 woven
  crossings · N flush joins · N caps`.

Vertex treatment (v5 D1 — zero orphan stroke tips): the junctions that
are NOT crossings get the three-way treatment. X pass-throughs carry
interlace breaks (above). T-ends — open strand ends lying strictly
inside a foreign band fill — are TRIMMED FLUSH UNDER the host: each
side polyline of the stub is truncated at the first UNION-EXIT crossing
walking inward from the foot (the first host-border crossing whose
point is strictly inside no foreign fill — overlapping hosts can put
one host's border inside a neighbour, so the walk continues past those),
and the band ring rebuilt across the cut; the host band stays unbroken
and nothing protrudes (a side that never exits the host union, or a cut
pair that crosses over, DELETES the strand — the renderers skip deleted
geometry). The trim runs to a FIXPOINT against the rebuilt geometry: a
cut clean against one pass's host union can land inside a REBUILT
foreign fill, so passes repeat (bounded; a stall deletes the offending
strand) until no open endpoint lies strictly inside a foreign fill —
the acceptance holds on the final plan, not just the first pass. Corners stay mitred (a turn is a join, never a break); ends
no host covers keep the square butt cap (the band ring closes across
the offset feet). The annotation counts the layering facts: woven
crossings, flush joins, caps — the acceptance metric is ZERO orphan
stroke tips (no band side-stroke endpoint strictly inside a foreign
band fill) over the whole registry.

Odd-junction treatment (bands v3, unchanged by v5) is the documented
most-nearly-opposite pairing: at an odd-degree vertex the darts pair
greedily by minimum straight-through deviation (ties to the greater
polar angle, then canonical adjacency order), one leftover dart stays
unpaired, and the vertex becomes a flat `OddPair` junction — strands
FLOW through the paired darts (it is not a crossing, so it carries no
break and no parity constraint). A 3-valent vertex yields one flowing
pair + one leftover end, a 5-valent one two pairs + one leftover end;
the leftover end is exactly the vertex treatment's territory (flush
under a host band, capped when no host covers it). Nothing is invented
at a junction: the leftover is a genuine open end. The verdict rides
two functions with a documented split (v4): the SVG comment channel
carries the regime-only note from `bands_annotation` ("interlace bands
— …" / "flat bands — …", the layering facts above), while the TUI
stderr note and the GUI canvas note carry the SOURCE-TAGGED verdict
from `edge_bands_annotation` ("edge bands (base polygon edges) —
interlace / flat (no woven crossings), …", the same layering facts).

Band width: `--band-w` when given; absent, the **base-edge default**
(`bands_default_band_w`, bands v8): `BAND_EDGE_RATIO = 0.16` × the wall
set's mean base-edge length (`mean_edge_length`, the arithmetic mean over
the unique base polygon edges — the segments the ribbons actually follow).
0.16 is the proportion measured on the reviewed base-edge cards
(pic-4-8-8 0.158, pic-3-6-3-6 0.157, pic-3-12-12 0.143, kisrhombille
0.162, kuniform-n13 0.149), so their ribbon weights stay as reviewed.
Width and edge scale together at any host scale, so dense patterns (many
short ray/sliver edges) get proportionally narrower ribbons than coarse
substrates at the same host scale.
*History:* bands v3 anchored the default to the Wichmann W85 panel's
strap width:spine midpoint (0.126) × `mean_strap_spine` (the wall map's
mean straight-run). On edge-wall maps that run telescopes through corners
and odd-pair junctions and counts a stop-less closed ring as its whole
perimeter, measuring 1.2–8× the mean base edge — the old default inflated
to 0.4–1.0× the median edge on dense Islamic cards (up to 3.4× on
isohedral cards). `mean_strap_spine` remains a public diagnostic metric,
not the width anchor.

The strand-class palette (`--palette`, `svg::band_paint_rgb`) recolours
the band fills and over-strand patches by crossing component: strands
united by a genuine crossing share a class (deterministic union-find,
ranked by first appearance); the common single-weave map is ONE class —
classic paints it ochre, the W85 strap reading. The strict `--decoration`
styles keep their fixed per-style paints (their plans carry no bands
verdict and render byte-identically — the bands pipeline never touches
them).

Worked example (verified):

```sh
cargo run -p tess-tui -- export --tiling hexagon --width 1200 --height 900 \
    --strapwork 60 --decoration fill --band-w 0.1 --out hexagon-fill-60.svg
```

237 tiles, 1807 faces (1220 lapis `data-deco="face0"` + 587 bone
`data-deco="face1"`), 1 paper rect, 0 NaN.

At generic δ the precondition gates fail loudly (exit 1, no file written):

```sh
cargo run -p tess-tui -- export --tiling square --width 1200 --height 900 \
    --strapwork 30 --decoration fill
# error: decoration 'fill' precondition failed: a ray ends on a host edge
# inside the view (a 2-valent end-cap at (-13.289, -9.000)) — the wall map
# does not close into a face tiling at this angle

cargo run -p tess-tui -- export --tiling snub-square --width 1200 --height 900 \
    --strapwork 60 --decoration interlace
# error: decoration 'interlace' precondition failed: 2300 open wall end(s)
# inside the view (degree-1 exits or ray end-caps, e.g. at (-13.227, -9.178))
# — strands do not close into a weave at this angle; generic contact angles
# give open strands, a classic angle (e.g. 45° on squares, 60° on hexagonal
# hosts) is required
```

Other regimes, also verified at the same scale:

- **fill, odd-degree map** (`hexagram --strapwork 45 --decoration fill`):
  `the wall map has 29792 odd-degree vertex/vertices inside the view (e.g. at (-13.308, -8.771)) — fill needs an Eulerian map (2- and 4-valent vertices only, Kaplan §3.7.1); generic contact angles open the strands, try a classic angle`
- **interlace, multi-strand crossings** (`triangle --strapwork 90 --decoration interlace`): `1829 crossing(s) are not crossed by exactly two strands inside the view (e.g. at (-13.000, -9.815)) — multi-strand crossings have no total over/under order`
- **bad style** (`--decoration weave`): `bad --decoration 'weave': expected fill | outline | interlace | outline-interlace`
- **no `--strapwork`** with `--decoration`: `--decoration requires --strapwork DEG or --deform PROFILE (the decoration decorates the strapwork walls)`
- **bad `--band-w`** (0 or negative): `--band-w must be a positive number`

## Medallion layer (third layer)

`--medallion-weave` (requires `--strapwork DEG`, mutually exclusive with
`--deform`) fuses the tiling's **medallion record** into the wall map:
the tile seeds that form the medallion's hull footprint stop firing
generic contact rays, and the record's exact figure chords take over at
the same edge midpoints; the chords fuse through the same 1e-6 dedup
grid, split at every crossing and T-junction with the generic walls
(design doc [medallion-third-layer-design.md](medallion-third-layer-design.md)).

- A tiling without a medallion layer renders **byte-identically** to the
  two-layer pipeline; flag off changes nothing anywhere.
- When the weave fails with an open end lying on the layer, the error
  **names the record** (the honesty case):
  `… — the witness lies on the medallion layer 'M172 {12/4} dodecagon ⊕ {6/2} hexagram' (declared absorption LandingIdentity): the weave at this contact angle does not absorb the record (law (L) requires theta_record = delta)`
- Two compositions currently carry a layer: `dodecagon-hexagram-honeycomb`
  (dodecagon `{12/4}` edge-midpoint chords + hexagram `{6/2}` tip
  triangles; seeds 0 and 1 suppressed) and `girih-quasiperiodic`
  (prototype 1: the `{10/3}` decagon rosette medallion; the decagon
  hull suppressed, the bobbin / bow-tie interstices kept in the map).
  Both declare an **interstitial secondary** (islamic expansion,
  phase 1): the optional `--interstitial-weave plain:<deg>|star:<deg>`
  chooses a figure on the card's interstice tiles (the generic wall
  layer re-fired at `deg`, or the 6-point Hankin star) and fuses it
  into the same layer as the primary record — chosen by the operator,
  never inferred from the map; the flag-absent render is
  byte-identical to `--medallion-weave` alone.
- **Coincidence regime** (verified, anchor A2): where a record chord class
  coincides with the generic firing at the host's classic angle, the fused
  map equals the full generic map exactly (sorted segment-multiset
  equality on the dedup grid, all four styles pass): 3.12.12 @ 60° with
  `{12/4}` chords, 4.8.8 @ 45° with `{8/2}` chords.
- The M172 composition has **no δ closing the fused weave** — the dodecagon
  chords need θ = 60° while the star chords need 90° — so `fill` fails on
  odd degree, `interlace` and `outline-interlace` fail with the named error
  above, and `outline` renders (design doc §7 A3 blocker; tests pin the
  counts).

## Classic-δ table

The 12 even-degree rows that pass all four styles' gates — verified at
1200×900, scale 1.0 (✓ = gates pass and the SVG is written). At generic δ the
same substrates fail (e.g. square @ 30°, hexagram @ 45°).

| Substrate | δ° | fill | outline | interlace | outline-interlace |
|---|---|:---:|:---:|:---:|:---:|
| square | 45 | ✓ | ✓ | ✓ | ✓ |
| square | 90 | ✓ | ✓ | ✓ | ✓ |
| hexagon | 30 | ✓ | ✓ | ✓ | ✓ |
| hexagon | 60 | ✓ | ✓ | ✓ | ✓ |
| triangle | 30 | ✓ | ✓ | ✓ | ✓ |
| triangle | 60 | ✓ | ✓ | ✓ | ✓ |
| trihexagonal | 60 | ✓ | ✓ | ✓ | ✓ |
| pic-3-6-3-6 | 60 | ✓ | ✓ | ✓ | ✓ |
| truncated-hexagonal | 60 | ✓ | ✓ | ✓ | ✓ |
| truncated-square | 45 | ✓ | ✓ | ✓ | ✓ |
| snub-trihexagonal | 60 | ✓ | ✓ | ✓ | ✓ |
| hexagram | 60 | ✓ | ✓ | ✓ | ✓ |

The three registered-module anchors — truncated-square @ 45°
(pic-4-8-8), trihexagonal @ 60° (pic-3-6-3-6), truncated-hexagonal @ 60°
(pic-3-12-12) — reproduce the registered PIC partitions exactly (wall
segments ≡ internal edges, verified by the `strapwork_layer_mode` anchors).

## Known gap (code, not docs) — fixed

At an earlier HEAD, `outline` / `interlace` / `outline-interlace` exported
successfully but wrote SVG path data containing `NaN` components in the
band/side-line rings: at a straight-through strand vertex (anti-parallel
legs, θ = π), `join_geometry` computed θ via `acos` — which loses
precision near −1 (measured θ = π − 2.1e-8 here, too far from the 1e-12
no-op tolerance) and fell through to the exact-mitre branch, whose two
parallel legs made `isect` divide by ~0 (0/0 → `NaN`). The fix detects the
straight-through case geometrically (cross product vanishes, θ ≈ π) and
emits the plain offset feet; `deco_d` and the `<line data-deco="over">`
path also drop non-finite coordinates defensively. The 12×4 classic-δ
matrix and the `decoration_finiteness_battery` test assert zero
non-finite coordinates. `fill` and the plain-walls render were always
clean.
