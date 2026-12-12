ALIVE-ACK

# Flag pair-wise composition matrix — census report

**Input**: `.scratch/exp-noops/noops.tsv` (3,198 rows: 13 flags × 246 cards) from the silent-no-op census.
**Part A** picks ≤2 cards per pair (eff∩eff preferred; else effect∩accept; else accept∩accept), spread across families; empty intersection → STRUCTURAL-EXCLUSION with ONE probe render.
**Part B** merges the two flags' argv shapes (dedupe shared scaffolding), renders the composed argv, and classifies the result against the two single-flag renders — reusing noops bytes/FNV on exact argv match (all 252 controls matched: `noops`, `matched_exact=True`).
**Part C** re-runs 3 cells (one BOTH-VISIBLE, one REFUSED, one ONLY-x) to check determinism, and cross-checks 2 fresh single-flag renders against noops bytes/FNV on exact argv overlap.

Canvas 1200×800. Metrics only; SVGs hashed then deleted (hash-then-delete). Driver: `.scratch/exp-pairs/raw/pairs-census.py`. Raw records: `.scratch/exp-pairs/raw/metrics.jsonl` (131 records: 126 Part B + 3 re-run + 2 cross-check). Flat export: `pairs.tsv`. Binary reused, never rebuilt (tip 2b0727b).

## Headline

- **78 unordered pairs** of 13 flags; **126 render rows** (39 eff∩eff-pref, 78 effect∩accept-pref, 9 STRUCTURAL-EXCLUSION probes).
- **25 BOTH-VISIBLE rows across 18 pairs** — the real composition targets (both flags visibly contribute).
- **63 ONLY-Fx rows across 40 distinct pairs** — composed render equals ONE single-flag render exactly: the other flag is **silently subsumed** (bytes identical).
- **33 REFUSED rows across 21 pairs**: 18 named mutually-exclusive / conflict gates + 3 empty-intersection probes refused on a non-named substrate/precondition reason (see below).
- **5 EQUAL-TO-SINGLES rows across 3 pairs** on cards where both flags are no-ops.
- **0 EVER OTHER** rows (no winner/no-winner ambiguity; every rendered row classifies cleanly).

## Verdict taxonomy (Part B, composed argv vs two singles)

| verdict | meaning |
|---|---|
| REFUSED | exit≠0 or `error:` in stderr |
| BOTH-VISIBLE | composed bytes differ from both single bytes |
| ONLY-F1 | composed bytes == f1 single bytes (f2 subsumed/silent) |
| ONLY-F2 | composed bytes == f2 single bytes (f1 subsumed/silent) |
| EQUAL-TO-SINGLES | composed bytes == both single bytes |
| OTHER | control missing/unavailable (never occurred) |

Byte comparison is FNV-1a64-compatible via exact byte equality (f1 match == fnv match by construction).

## Pair-level verdict table (78 pairs)

| pair | pref_class | conflict | picked cards | verdict(s) |
|---|---|---|---|---|
| dual-overlay×highlight-reflected | effect∩accept | — | cairo-pentagonal, deltoidal-trihexagonal | ONLY-F1×2 |
| dual-overlay×highlight-supertiles | effect∩accept | — | cairo-pentagonal, deltoidal-trihexagonal | ONLY-F1×2 |
| dual-overlay×interstitial-weave-plain-26 | STRUCTURAL-EXCLUSION | yes | dodecagon-hexagram-honeycomb | REFUSED×1 |
| dual-overlay×interstitial-weave-star-26 | STRUCTURAL-EXCLUSION | yes | dodecagon-hexagram-honeycomb | REFUSED×1 |
| dual-overlay×large-tile-outline | effect∩accept | — | cairo-pentagonal, deltoidal-trihexagonal | ONLY-F1×2 |
| dual-overlay×medallion-weave | effect∩accept | yes | cairo-pentagonal, deltoidal-trihexagonal | REFUSED×2 |
| dual-overlay×motif-22e | STRUCTURAL-EXCLUSION | yes | ammann-beenker | REFUSED×1 |
| dual-overlay×prototile-insets | effect∩accept | yes | cairo-pentagonal, deltoidal-trihexagonal | REFUSED×2 |
| dual-overlay×strapwork-bands | STRUCTURAL-EXCLUSION | yes | girih-w85 | REFUSED×1 |
| dual-overlay×symmetry-overlay | eff∩eff | — | cairo-pentagonal, deltoidal-trihexagonal | ONLY-F1×2 |
| dual-overlay×tile-marks | effect∩accept | yes | cairo-pentagonal, deltoidal-trihexagonal | REFUSED×2 |
| dual-overlay×vertex-orbits | eff∩eff | yes | cairo-pentagonal, deltoidal-trihexagonal | REFUSED×2 |
| highlight-reflected×highlight-supertiles | effect∩accept | — | ammann-a3, armchair | EQUAL-TO-SINGLES×2 |
| highlight-reflected×interstitial-weave-plain-26 | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F2×1 |
| highlight-reflected×interstitial-weave-star-26 | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F2×1 |
| highlight-reflected×large-tile-outline | eff∩eff | — | hat | BOTH-VISIBLE×1 |
| highlight-reflected×medallion-weave | effect∩accept | — | dodecagon-hexagram-honeycomb, hat | BOTH-VISIBLE×1/ONLY-F2×1 |
| highlight-reflected×motif-22e | effect∩accept | — | ammann-beenker, penrose | ONLY-F2×2 |
| highlight-reflected×prototile-insets | effect∩accept | — | armchair, chair | ONLY-F2×2 |
| highlight-reflected×strapwork-bands | effect∩accept | yes | girih-w85, hexagram | REFUSED×2 |
| highlight-reflected×symmetry-overlay | effect∩accept | — | alcove-cut-grid, basketweave | ONLY-F2×2 |
| highlight-reflected×tile-marks | effect∩accept | — | hat, ih1-p1-hexagon | ONLY-F1×1/ONLY-F2×1 |
| highlight-reflected×vertex-orbits | eff∩eff | — | hat | BOTH-VISIBLE×1 |
| highlight-supertiles×interstitial-weave-plain-26 | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F2×1 |
| highlight-supertiles×interstitial-weave-star-26 | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F2×1 |
| highlight-supertiles×large-tile-outline | eff∩eff | — | spectre, turtle | ONLY-F2×2 |
| highlight-supertiles×medallion-weave | effect∩accept | — | ammann-a3, armchair | ONLY-F2×2 |
| highlight-supertiles×motif-22e | eff∩eff | — | ammann-beenker, penrose | ONLY-F2×2 |
| highlight-supertiles×prototile-insets | eff∩eff | — | armchair, chair | ONLY-F2×2 |
| highlight-supertiles×strapwork-bands | effect∩accept | yes | girih-w85, hexagram | REFUSED×2 |
| highlight-supertiles×symmetry-overlay | effect∩accept | — | alcove-cut-grid, ammann-a3 | ONLY-F2×1/EQUAL-TO-SINGLES×1 |
| highlight-supertiles×tile-marks | effect∩accept | — | ammann-a3, armchair | EQUAL-TO-SINGLES×2 |
| highlight-supertiles×vertex-orbits | eff∩eff | — | ammann-a3, armchair | ONLY-F2×2 |
| interstitial-weave-plain-26×interstitial-weave-star-26 | eff∩eff | yes | dodecagon-hexagram-honeycomb | ONLY-F2×1 |
| interstitial-weave-plain-26×large-tile-outline | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-plain-26×medallion-weave | eff∩eff | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-plain-26×motif-22e | STRUCTURAL-EXCLUSION | yes | dodecagon-hexagram-honeycomb | REFUSED×1 |
| interstitial-weave-plain-26×prototile-insets | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-plain-26×strapwork-bands | STRUCTURAL-EXCLUSION | — | dodecagon-hexagram-honeycomb | REFUSED×1 |
| interstitial-weave-plain-26×symmetry-overlay | eff∩eff | — | dodecagon-hexagram-honeycomb | BOTH-VISIBLE×1 |
| interstitial-weave-plain-26×tile-marks | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-plain-26×vertex-orbits | eff∩eff | — | dodecagon-hexagram-honeycomb | BOTH-VISIBLE×1 |
| interstitial-weave-star-26×large-tile-outline | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-star-26×medallion-weave | eff∩eff | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-star-26×motif-22e | STRUCTURAL-EXCLUSION | yes | dodecagon-hexagram-honeycomb | REFUSED×1 |
| interstitial-weave-star-26×prototile-insets | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-star-26×strapwork-bands | STRUCTURAL-EXCLUSION | — | dodecagon-hexagram-honeycomb | REFUSED×1 |
| interstitial-weave-star-26×symmetry-overlay | eff∩eff | — | dodecagon-hexagram-honeycomb | BOTH-VISIBLE×1 |
| interstitial-weave-star-26×tile-marks | effect∩accept | — | dodecagon-hexagram-honeycomb | ONLY-F1×1 |
| interstitial-weave-star-26×vertex-orbits | eff∩eff | — | dodecagon-hexagram-honeycomb | BOTH-VISIBLE×1 |
| large-tile-outline×medallion-weave | effect∩accept | — | dodecagon-hexagram-honeycomb, hat | BOTH-VISIBLE×1/ONLY-F2×1 |
| large-tile-outline×motif-22e | effect∩accept | — | ammann-beenker, penrose | ONLY-F2×2 |
| large-tile-outline×prototile-insets | effect∩accept | — | armchair, chair | ONLY-F2×2 |
| large-tile-outline×strapwork-bands | effect∩accept | yes | girih-w85, hexagram | REFUSED×2 |
| large-tile-outline×symmetry-overlay | effect∩accept | — | alcove-cut-grid, basketweave | ONLY-F2×2 |
| large-tile-outline×tile-marks | effect∩accept | — | hat, ih1-p1-hexagon | ONLY-F1×1/ONLY-F2×1 |
| large-tile-outline×vertex-orbits | eff∩eff | — | hat, spectre | BOTH-VISIBLE×2 |
| medallion-weave×motif-22e | effect∩accept | yes | ammann-beenker, penrose | REFUSED×2 |
| medallion-weave×prototile-insets | effect∩accept | — | armchair, chair | BOTH-VISIBLE×2 |
| medallion-weave×strapwork-bands | effect∩accept | — | girih-w85, hexagram | ONLY-F2×2 |
| medallion-weave×symmetry-overlay | eff∩eff | — | dodecagon-hexagram-honeycomb | BOTH-VISIBLE×1 |
| medallion-weave×tile-marks | effect∩accept | — | dodecagon-hexagram-honeycomb, ih1-p1-hexagon | BOTH-VISIBLE×1/ONLY-F1×1 |
| medallion-weave×vertex-orbits | eff∩eff | — | dodecagon-hexagram-honeycomb | BOTH-VISIBLE×1 |
| motif-22e×prototile-insets | effect∩accept | — | ammann-beenker, penrose | ONLY-F1×2 |
| motif-22e×strapwork-bands | STRUCTURAL-EXCLUSION | — | ammann-beenker | REFUSED×1 |
| motif-22e×symmetry-overlay | effect∩accept | — | ammann-beenker, penrose | ONLY-F1×2 |
| motif-22e×tile-marks | effect∩accept | — | ammann-beenker, penrose | ONLY-F1×2 |
| motif-22e×vertex-orbits | eff∩eff | — | ammann-beenker, penrose | BOTH-VISIBLE×2 |
| prototile-insets×strapwork-bands | effect∩accept | yes | girih-w85, hexagram | REFUSED×2 |
| prototile-insets×symmetry-overlay | effect∩accept | — | alcove-cut-grid, armchair | ONLY-F1×1/ONLY-F2×1 |
| prototile-insets×tile-marks | effect∩accept | — | armchair, chair | ONLY-F1×2 |
| prototile-insets×vertex-orbits | eff∩eff | — | armchair, chair | BOTH-VISIBLE×2 |
| strapwork-bands×symmetry-overlay | eff∩eff | yes | girih-w85, hexagram | REFUSED×2 |
| strapwork-bands×tile-marks | effect∩accept | yes | girih-w85, hexagram | REFUSED×2 |
| strapwork-bands×vertex-orbits | eff∩eff | yes | hexagram, pic-3-6-3-6 | REFUSED×2 |
| symmetry-overlay×tile-marks | eff∩eff | — | ih1-p1-hexagon, ih10-p3-hexagon | BOTH-VISIBLE×2 |
| symmetry-overlay×vertex-orbits | eff∩eff | — | alcove-cut-grid, basketweave | BOTH-VISIBLE×2 |
| tile-marks×vertex-orbits | eff∩eff | — | ih1-p1-hexagon, ih10-p3-hexagon | BOTH-VISIBLE×2 |

Legend: `eff∩eff` / `effect∩accept` = Part A preference class (which accept-set the picked cards come from); `conflict=yes` = named mutually-exclusive pair or same-flag-different-value pair as recorded in the driver's `CONFLICT_RULES`.

## BOTH-VISIBLE pairs (both flags visibly contribute — the real composition targets)

25 rows across 18 pairs — composed SVG bytes differ from both singles:

| pair | card | f1 bytes | f2 bytes | composed bytes | svg paths | svg groups |
|---|---|---|---|---|---|---|
| highlight-reflected×large-tile-outline | hat | 29045 | 42780 | 42787 | 189 | 3 |
| highlight-reflected×medallion-weave | hat | 29045 | 326108 | 326115 | 126 | 3 |
| highlight-reflected×vertex-orbits | hat | 29045 | 37800 | 37807 | 126 | 6 |
| interstitial-weave-plain-26×symmetry-overlay | dodecagon-hexagram-honeycomb | 12206109 | 1098741 | 12652465 | 4379 | 1425 |
| interstitial-weave-plain-26×vertex-orbits | dodecagon-hexagram-honeycomb | 12206109 | 853916 | 12407640 | 4378 | 6 |
| interstitial-weave-star-26×symmetry-overlay | dodecagon-hexagram-honeycomb | 8899233 | 1098741 | 9345589 | 4379 | 1425 |
| interstitial-weave-star-26×vertex-orbits | dodecagon-hexagram-honeycomb | 8899233 | 853916 | 9100764 | 4378 | 6 |
| large-tile-outline×medallion-weave | hat | 42780 | 326108 | 339850 | 189 | 4 |
| large-tile-outline×vertex-orbits | hat | 42780 | 37800 | 51542 | 189 | 7 |
| large-tile-outline×vertex-orbits | spectre | 70652 | 62607 | 85367 | 294 | 7 |
| medallion-weave×prototile-insets | armchair | 536658 | 188522 | 679431 | 1152 | 4 |
| medallion-weave×prototile-insets | chair | 791753 | 247433 | 979204 | 1512 | 4 |
| medallion-weave×symmetry-overlay | dodecagon-hexagram-honeycomb | 6414093 | 1098741 | 6860449 | 4379 | 1425 |
| medallion-weave×tile-marks | ih1-p1-hexagon | 21561709 | 1100359 | 22234497 | 4860 | 4 |
| medallion-weave×vertex-orbits | dodecagon-hexagram-honeycomb | 6414093 | 853916 | 6615624 | 4378 | 6 |
| motif-22e×vertex-orbits | ammann-beenker | 4453345 | 160334 | 4471006 | 1652 | 10 |
| motif-22e×vertex-orbits | penrose | 17865753 | 468282 | 17884294 | 5872 | 17 |
| prototile-insets×vertex-orbits | armchair | 188522 | 56311 | 199084 | 1152 | 6 |
| prototile-insets×vertex-orbits | chair | 247433 | 75821 | 263272 | 1512 | 6 |
| symmetry-overlay×tile-marks | ih1-p1-hexagon | 427799 | 1100359 | 1100587 | 4861 | 4 |
| symmetry-overlay×tile-marks | ih10-p3-hexagon | 474934 | 583649 | 801528 | 2368 | 705 |
| symmetry-overlay×vertex-orbits | alcove-cut-grid | 218900 | 179554 | 234275 | 2305 | 177 |
| symmetry-overlay×vertex-orbits | basketweave | 755930 | 117707 | 786456 | 737 | 2182 |
| tile-marks×vertex-orbits | ih1-p1-hexagon | 1100359 | 627455 | 1300243 | 4860 | 6 |
| tile-marks×vertex-orbits | ih10-p3-hexagon | 583649 | 364452 | 691046 | 2367 | 6 |

## Suppression pattern (ONLY-F1 / ONLY-F2 rows — composed == one single)

Across these 63 rows the composed render is byte-identical to one of the two singles (the other flag's contribution is invisible). Grouped by the flag that gets subsumed:

### fs2 subsumed (composed == f1 single; f2 flag invisible)

| subsumed flag | rows |
|---|---|
| tile-marks | 9 |
| symmetry-overlay | 5 |
| large-tile-outline | 4 |
| prototile-insets | 4 |
| highlight-reflected | 2 |
| highlight-supertiles | 2 |
| medallion-weave | 2 |

### fs1 subsumed (composed == f2 single; f1 flag invisible)

| subsumed flag | rows |
|---|---|
| highlight-supertiles | 13 |
| highlight-reflected | 10 |
| large-tile-outline | 8 |
| medallion-weave | 2 |
| interstitial-weave-plain-26 | 1 |
| prototile-insets | 1 |

Notable structural explanations (verified by hand + byte/structure parsing):
- **dual-overlay** never composes with any overlay toggle — the two-group overlay render path silently ignores low-priority overlay flags (no gate is raised, so the composed render is byte-identical to the dual-overlay single: ONLY-F1) or the pair is a named-refusal conflict (REFUSED). All 7 dual-overlay×overlay pairs: highlight-reflected, highlight-supertiles, large-tile-outline and symmetry-overlay → ONLY-F1 (silently subsumed); prototile-insets, tile-marks and vertex-orbits → REFUSED (named gate).
- **medallion-weave is subsumed by interstitial-weave** — medallion-weave×interstitial-weave-plain/star-26 both render identical bytes to the plain/star interstitial single (the weave is silently absorbed).
- **highlight-reflected / highlight-supertiles / large-tile-outline** are subsumed by flag-2 in nearly every overlay×scaffolding composition — the composed render is byte-identical to the scaffolding single.
- **Plain:26 subsumed by star:26** — `interstitial-weave-plain-26×interstitial-weave-star-26` (same flag, different value; parse last-wins) is byte-identical to the star:26 single, i.e. star:26 applied after plain:26 overwrites the plain:26 value.

## EQUAL-TO-SINGLES rows (both flags are no-ops on the picked card)

| pair | card | bytes |
|---|---|---|
| highlight-reflected×highlight-supertiles | ammann-a3 | 1230 |
| highlight-reflected×highlight-supertiles | armchair | 45749 |
| highlight-supertiles×symmetry-overlay | ammann-a3 | 1230 |
| highlight-supertiles×tile-marks | ammann-a3 | 1230 |
| highlight-supertiles×tile-marks | armchair | 45749 |

## Named-refusal conflicts (18 pairs)

Each pair below is recorded as a named mutually-exclusive / conflict pair in the driver's `CONFLICT_RULES` (from tess-tui's named gates in main.rs). The composed argv is still rendered — the named refusal verbatim is captured:

### dual-overlay×interstitial-weave-plain-26

- rule: named refusal: dual-overlay×interstitial-weave (main.rs L642)
- stderr verbatim: `error: --interstitial-weave is not applicable with --dual-overlay (the secondary fuses the interstitial layer into the wall map, which the two-group overlay render does not support)`

### dual-overlay×interstitial-weave-star-26

- rule: named refusal: dual-overlay×interstitial-weave (main.rs L642)
- stderr verbatim: `error: --interstitial-weave is not applicable with --dual-overlay (the secondary fuses the interstitial layer into the wall map, which the two-group overlay render does not support)`

### dual-overlay×medallion-weave

- rule: named refusal: dual-overlay×medallion-weave (main.rs L698)
- stderr verbatim: `error: --dual-overlay is not applicable with --medallion-weave (the weave fuses the medallion third layer into the wall map, which the two-group overlay render does not support)`

### dual-overlay×motif-22e

- rule: named refusal: dual-overlay×motif (main.rs L704)
- stderr verbatim: `error: --dual-overlay is not applicable with --motif (the motif fuses the record layer into the wall map, which the two-group overlay render does not support)`

### dual-overlay×prototile-insets

- rule: named refusal: dual-overlay×prototile-insets (main.rs L759)
- stderr verbatim: `error: --prototile-insets is not applicable with --dual-overlay (the two-group overlay render would silently drop the insets)`

### dual-overlay×strapwork-bands

- rule: named refusal: dual-overlay in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --dual-overlay is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

### dual-overlay×tile-marks

- rule: named refusal: dual-overlay×tile-marks (main.rs L747)
- stderr verbatim: `error: --tile-marks is not applicable with --dual-overlay (the marks name the copies of one single-tiling render; the two-group overlay render would silently drop them)`

### dual-overlay×vertex-orbits

- rule: named refusal: dual-overlay×vertex-orbits (main.rs L717)
- stderr verbatim: `error: --vertex-orbits is not applicable with --dual-overlay (the dual frame's vertices are the primal's face centers, so the primal's orbit dots would not track the dual's geometry)`

### highlight-reflected×strapwork-bands

- rule: named refusal: in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --highlight-reflected is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

### highlight-supertiles×strapwork-bands

- rule: named refusal: in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --highlight-supertiles is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

### interstitial-weave-plain-26×motif-22e

- rule: named refusal: interstitial-weave×motif (main.rs L636)
- stderr verbatim: `error: --motif and --medallion-weave are mutually exclusive: both select the medallion third layer`

### interstitial-weave-star-26×motif-22e

- rule: named refusal: interstitial-weave×motif (main.rs L636)
- stderr verbatim: `error: --motif and --medallion-weave are mutually exclusive: both select the medallion third layer`

### large-tile-outline×strapwork-bands

- rule: named refusal: in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --large-tile-outline is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

### medallion-weave×motif-22e

- rule: named refusal: medallion-weave×motif (main.rs L623)
- stderr verbatim: `error: --motif and --medallion-weave are mutually exclusive: both select the medallion third layer`

### prototile-insets×strapwork-bands

- rule: named refusal: in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --prototile-insets is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

### strapwork-bands×symmetry-overlay

- rule: named refusal: in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --symmetry-overlay is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

### strapwork-bands×tile-marks

- rule: named refusal: in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --tile-marks is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

### strapwork-bands×vertex-orbits

- rule: named refusal: in strapwork-bands loop (main.rs L791)
- stderr verbatim: `error: --vertex-orbits is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render)`

Same-flag / different-value pair (`interstitial-weave-plain-26×interstitial-weave-star-26`) is NOT a named refusal — parse last-wins (see Suppression pattern).

## STRUCTURAL-EXCLUSION pairs (9, one probe render each)

These pairs have an empty accept-set intersection (no card accepts both flags); a single probe render captures the refusal verbatim. Six of nine are ALSO named-refusal conflict pairs (dual-overlay×… and interstitial-weave×motif-22e); three are refused on a non-named substrate/precondition reason:

| pair | probe card | refusal (verbatim) |
|---|---|---|
| dual-overlay×interstitial-weave-plain-26 | dodecagon-hexagram-honeycomb | error: --interstitial-weave is not applicable with --dual-overlay (the secondary fuses the interstitial layer into the wall map, which the two-group overlay render does not support) |
| dual-overlay×interstitial-weave-star-26 | dodecagon-hexagram-honeycomb | error: --interstitial-weave is not applicable with --dual-overlay (the secondary fuses the interstitial layer into the wall map, which the two-group overlay render does not support) |
| dual-overlay×motif-22e | ammann-beenker | error: --dual-overlay is not applicable with --motif (the motif fuses the record layer into the wall map, which the two-group overlay render does not support) |
| dual-overlay×strapwork-bands | girih-w85 | error: --dual-overlay is not applicable with --strapwork-bands (the strapwork-bands render replaces the tiling render) |
| interstitial-weave-plain-26×motif-22e | dodecagon-hexagram-honeycomb | error: --motif and --medallion-weave are mutually exclusive: both select the medallion third layer |
| interstitial-weave-plain-26×strapwork-bands | dodecagon-hexagram-honeycomb | error: decoration 'fill' precondition failed: the wall map has 27648 odd-degree vertex/vertices inside the view (e.g. at (-14.997, -9.250)) — fill needs an Eulerian map (2- and 4-valent vertices only, |
| interstitial-weave-star-26×motif-22e | dodecagon-hexagram-honeycomb | error: --motif and --medallion-weave are mutually exclusive: both select the medallion third layer |
| interstitial-weave-star-26×strapwork-bands | dodecagon-hexagram-honeycomb | error: decoration 'fill' precondition failed: the wall map has 21988 odd-degree vertex/vertices inside the view (e.g. at (-14.997, -9.250)) — fill needs an Eulerian map (2- and 4-valent vertices only, |
| motif-22e×strapwork-bands | ammann-beenker | error: --strapwork-bands applies only to islamic-family substrates; tiling 'ammann-beenker' is not an islamic substrate |

Full verbatim stderr for the three non-conflict STRUCTURAL-EXCLUSION probes:

**interstitial-weave-plain-26×strapwork-bands** @ dodecagon-hexagram-honeycomb:

```
error: decoration 'fill' precondition failed: the wall map has 27648 odd-degree vertex/vertices inside the view (e.g. at (-14.997, -9.250)) — fill needs an Eulerian map (2- and 4-valent vertices only, Kaplan §3.7.1); generic contact angles open the strands, try a classic angle
```

**interstitial-weave-star-26×strapwork-bands** @ dodecagon-hexagram-honeycomb:

```
error: decoration 'fill' precondition failed: the wall map has 21988 odd-degree vertex/vertices inside the view (e.g. at (-14.997, -9.250)) — fill needs an Eulerian map (2- and 4-valent vertices only, Kaplan §3.7.1); generic contact angles open the strands, try a classic angle
```

**motif-22e×strapwork-bands** @ ammann-beenker:

```
error: --strapwork-bands applies only to islamic-family substrates; tiling 'ammann-beenker' is not an islamic substrate
```

## Part C — determinism re-run + cross-check

### Determinism (3 re-runs of 3 cells; 1 BOTH-VISIBLE, 1 REFUSED, 1 ONLY-x)

| cell | verdict | exit parity | bytes parity | FNV parity | stderr parity | all parity |
|---|---|---|---|---|---|---|
| highlight-reflected×large-tile-outline__hat | BOTH-VISIBLE | True | True | True | True | True |
| dual-overlay×interstitial-weave-plain-26__dodecagon-hexagram-honeycomb | REFUSED | True | True | True | True | True |
| dual-overlay×symmetry-overlay__cairo-pentagonal | ONLY-F1 | True | True | True | True | True |

**3/3 re-runs fully deterministic** (exit, bytes, FNV, stderr identical).

### Cross-check (2 fresh single-flag renders vs noops values on exact argv overlap)

| flag | card | fresh bytes | noops bytes | fresh FNV | noops FNV | parity |
|---|---|---|---|---|---|---|
| symmetry-overlay | hexagon | 514938 | 514938 | 9818523375067379032 | 9818523375067379032 | True |
| highlight-reflected | hat | 29045 | 29045 | 3624608723874607483 | 3624608723874607483 | True |

**2/2 cross-checks parity=True** (fresh render matches noops verbatim).

## Pair-level counts (accept-set intersections from input noops.tsv)

| pref class | pairs | render rows |
|---|---|---|
| eff∩eff | 25 | 39 |
| effect∩accept | 44 | 78 |
| accept∩accept | 0 | 0 |
| STRUCTURAL-EXCLUSION | 9 | 9 |

## Overall verdict distribution (126 render rows)

| verdict | rows | distinct pairs |
|---|---|---|
| ONLY-F2 | 35 | 23 |
| REFUSED | 33 | 21 |
| ONLY-F1 | 28 | 20 |
| BOTH-VISIBLE | 25 | 18 |
| EQUAL-TO-SINGLES | 5 | 3 |

## Experimental-tab implications

**Compose cleanly (BOTH-VISIBLE, both flags visibly contribute):**

`highlight-reflected×large-tile-outline`, `highlight-reflected×medallion-weave` (on hat), `highlight-reflected×vertex-orbits`, `interstitial-weave-plain-26×symmetry-overlay`, `interstitial-weave-plain-26×vertex-orbits`, `interstitial-weave-star-26×symmetry-overlay`, `interstitial-weave-star-26×vertex-orbits`, `large-tile-outline×medallion-weave` (on hat), `large-tile-outline×vertex-orbits`, `medallion-weave×prototile-insets`, `medallion-weave×symmetry-overlay`, `medallion-weave×tile-marks` (on ih1-p1-hexagon), `medallion-weave×vertex-orbits`, `motif-22e×vertex-orbits`, `prototile-insets×vertex-orbits`, `symmetry-overlay×tile-marks`, `symmetry-overlay×vertex-orbits`, `tile-marks×vertex-orbits`.

**Subsume silently (ONLY-F1 / ONLY-F2 — the other flag does nothing; do NOT present these as composition):**

All dual-overlay × overlay pairs (7 ONLY-F1 + 4 named-refusal), all overlay × scaffolding pairs except the hat/dodecagon/ih1-p1-hexagon exceptions above, all plain:26/star:26 × non-interstitial scaffoldings, all highlight/large-tile-outline × medallion-weave/motif-22e/prototile-insets/tile-marks/vertex-orbits except the BOTH-VISIBLE exceptions, and every dual-overlay × symmetry-overlay/highlight-supertiles/large-tile-outline/highlight-reflected/prototile-insets composition (dual wins silently).

**Named refusals (hard error, verbatim in the pairs.tsv / this report):**

dual-overlay × {interstitial-weave-plain-26, interstitial-weave-star-26, medallion-weave, motif-22e, prototile-insets, strapwork-bands, tile-marks, vertex-orbits} — 8 pairs (four of the eight are also STRUCTURAL-EXCLUSION: the two interstitial-weave pairs + motif-22e + strapwork-bands); {highlight-reflected, highlight-supertiles, large-tile-outline, prototile-insets, symmetry-overlay, tile-marks, vertex-orbits} × strapwork-bands — 7 pairs (all refused in the strapwork-bands loop); interstitial-weave-plain/star-26 × motif-22e — 2 pairs (both STRUCTURAL-EXCLUSION); medallion-weave × motif-22e — 1 pair. Total: 18 named-refusal pairs.

**STRUCTURAL-EXCLUSION (empty accept-set intersection; the probe render refuses):**

dual-overlay × {interstitial-weave-plain-26, interstitial-weave-star-26, motif-22e, strapwork-bands}; interstitial-weave × {motif-22e, strapwork-bands} (both plain:26 and star:26); motif-22e × strapwork-bands. Six of these are additionally named-refusal conflicts (dual-overlay×…, interstitial-weave×motif-22e); three (interstitial-weave×strapwork-bands ×2, motif-22e×strapwork-bands) are refused on substrate/precondition reason.

**Same-flag different-value pair** — `interstitial-weave-plain-26×interstitial-weave-star-26`: not a named refusal; the two argv occurrences parse last-wins and the composed render is byte-identical to the star:26 single (plain:26 silently overwritten).

## Deliverables

- `pairs.tsv` — 131 rows (126 Part B + 3 re-run + 2 cross-check), 29 columns.
- `raw/metrics.jsonl` — 131 raw records (append-only, fsync per row).
- `raw/metrics.json` — same deduped by id.
- `raw/pairs-census.py` — the driver (Part A plan + Part B render + Part C idempotency).
- `raw/make-pairs-tsv.py` — TSV generator.
- `raw/make-report.py` — this generator (REPORT.md is reproducible from metrics.jsonl).

## Caveats

- Part A card picks ≤2 cards per pair and spreads families; verdicts above reflect the picked cards only, not every card in the accept-set. BOTH-VISIBLE rows are evidence for composition, not proof for every card.
- REFUSED rows are class-level refusals: the named refusal is verbatim, but no-SVG means no pixel-level subsumption claim can be made for them.
- ONLY-F1/ONLY-F2 rows prove the other flag contributed zero bytes on the picked card — not that it is structurally incompatible. The dual-overlay×overlay rows are silent-drop behaviors (named gate absent), not named refusals.
- The `EQUAL-TO-SINGLES` rows are cards where both flags are no-ops (no visible contribution from either) — a shared degenerate outcome, not a composition.
- Cross-check parity for the two singles is exact (fresh render == noops bytes/FNV for `symmetry-overlay×hexagon` and `highlight-reflected×hat`) — verified post-repair of the control-provenance lookup bug.
