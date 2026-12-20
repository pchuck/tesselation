# Isohedral types family

The parameterized isohedral (IH) types — Grünbaum–Shephard's IH1–IH93
monohedral tiling types realized as incidence symbols (tile symbol +
adjacency symbol) over their topologies, with shaped edges as exact
per-orbit polylines so tiles stay polygons and the coverage contracts
hold. The "Escher arc" (PROPOSED.md §13); design doc:
[docs/isohedral-generator-design.md](../isohedral-generator-design.md).

Data attribution: all 81 shipped instances are Tactile incidence-symbol
data — the incidence symbols are fitted against Tactile's records (see
the design doc §2.1). The Tactile credit lives on this page rather than on
the cards; an About panel carrying the full credits is planned later.

Code: `crates/tess-tilings/src/families/isohedral/` — cargo feature
`isohedral` (default-on).
Adding a tiling here touches only this family: `families/isohedral.rs`
(module decl, one `TILINGS` const-array entry — the family's single
registration source — plus the classification arm and the family census
count) and the new module with its doc row below: `register` and the
census ids derive from the table (review X1). The registry-wide census
pins (`census.rs` + `lib.rs`, the UI/integration test totals,
README/INDEX/TAXONOMY prose) are orchestrator-owned — not part of this
edit.
Work briefs: `docs/briefs/TEMPLATE.md`; fleet protocol: `tessellix/AGENTS.md`.

## Implemented (81 tilings)

| id | IH type | topology | group | notes |
|---|---|---|---|---|
| `ih1-p1-hexagon` | IH1 | 6³ honeycomb (dual: triangular) | p1 | unconstrained hexagon; 3 freeform (J) edge orbits; 4 shape params; 1 aspect |
| `ih2-pg-hexagon` | IH2 | V3.3.3.3.3.3 (dual: triangular) | pg | hexagon; 4 shape params; edge orbits J, J, J; 2 aspects |
| `ih3-pg-hexagon` | IH3 | V3.3.3.3.3.3 (dual: triangular) | pg | hexagon; 4 shape params; edge orbits J, J, J; 2 aspects |
| `ih4-p2-hexagon` | IH4 | V3.3.3.3.3.3 (dual: triangular) | p2 | hexagon; 6 shape params; edge orbits S, J, S, S, S; 2 aspects |
| `ih5-pgg-hexagon` | IH5 | V3.3.3.3.3.3 (dual: triangular) | pgg | hexagon; 5 shape params; edge orbits S, J, J, S; 4 aspects |
| `ih6-pgg-hexagon` | IH6 | 6³ honeycomb (dual: triangular) | pgg | 2 rotation-paired (U) + 2 freeform (J) orbits; 5 shape params; 4 aspects |
| `ih7-p3-hexagon` | IH7 | 6³ honeycomb (dual: triangular) | p3 | 3 freeform (J) orbits with showpiece curves; record in Q(√3); 2 shape params; 3 aspects |
| `ih8-p2-hexagon` | IH8 | V3.3.3.3.3.3 (dual: triangular) | p2 | hexagon; 4 shape params; edge orbits S, S, S; 1 aspect |
| `ih9-pgg-hexagon` | IH9 | V3.3.3.3.3.3 (dual: triangular) | pgg | hexagon; 3 shape params; edge orbits S, J; 2 aspects |
| `ih10-p3-hexagon` | IH10 | 6³ honeycomb (dual: triangular) | p3 | regular hexagon: no shape freedom (np=0, exact regular vertex set in Q(√3)); 1 freeform (J) orbit with the variant arc (keeps tilesym c3 — canonical arcs would over-realize); 1 aspect |
| `ih11-p6-hexagon` | IH11 | V3.3.3.3.3.3 (dual: triangular) | p6 | hexagon; no shape freedom (np=0); edge orbits S; 1 aspect |
| `ih12-cm-hexagon` | IH12 | V3.3.3.3.3.3 (dual: triangular) | cm | hexagon; 2 shape params; edge orbits U, J; 1 aspect |
| `ih13-pmg-hexagon` | IH13 | V3.3.3.3.3.3 (dual: triangular) | pmg | hexagon; 3 shape params; edge orbits U, S, S; 2 aspects |
| `ih14-cm-hexagon` | IH14 | V3.3.3.3.3.3 (dual: triangular) | cm | hexagon; 2 shape params; edge orbits J, I; 1 aspect |
| `ih15-pmg-hexagon` | IH15 | V3.3.3.3.3.3 (dual: triangular) | pmg | hexagon; 3 shape params; edge orbits S, I, S; 2 aspects |
| `ih16-p31m-hexagon` | IH16 | V3.3.3.3.3.3 (dual: triangular) | p31m | hexagon; 1 shape param; edge orbits I, J; 3 aspects |
| `ih17-cmm-hexagon` | IH17 | V3.3.3.3.3.3 (dual: triangular) | cmm | hexagon; 2 shape params; edge orbits I, S; 1 aspect |
| `ih18-p31m-hexagon` | IH18 | V3.3.3.3.3.3 (dual: triangular) | p31m | hexagon; no shape freedom (np=0); edge orbits U; 1 aspect |
| `ih20-p6m-hexagon` | IH20 | V3.3.3.3.3.3 (dual: triangular) | p6m | hexagon; no shape freedom (np=0); edge orbits I; 1 aspect |
| `ih21-p6-pentagon` | IH21 | V3.3.3.3.6 (dual: snub trihexagonal) | p6 | pentagon; 2 shape params; edge orbits S, J, J; 6 aspects |
| `ih22-cm-pentagon` | IH22 | V3.3.3.4.4 (dual: elongated triangular) | cm | pentagon; 3 shape params; edge orbits J, J, I; 2 aspects |
| `ih23-p2-pentagon` | IH23 | V3.3.3.4.4 (dual: elongated triangular) | p2 | pentagon; 4 shape params; edge orbits S, S, J, S; 2 aspects |
| `ih24-pmg-pentagon` | IH24 | V3.3.3.4.4 (dual: elongated triangular) | pmg | pentagon; 4 shape params; edge orbits S, S, J, I; 4 aspects |
| `ih25-pgg-pentagon` | IH25 | V3.3.3.4.4 (dual: elongated triangular) | pgg | pentagon; 3 shape params; edge orbits J, J, S; 4 aspects |
| `ih26-cmm-pentagon` | IH26 | V3.3.3.4.4 (dual: elongated triangular) | cmm | pentagon; 2 shape params; edge orbits S, I, I; 2 aspects |
| `ih27-pgg-pentagon` | IH27 | Cairo V3.3.4.3.4 (dual: snub square) | pgg | pentagon; 1 U + 2 J orbits; 3 shape params; 4 aspects; isohedral variant — deliberate edge deformation, not a pentagon type |
| `ih28-p4-pentagon` | IH28 | V3.3.4.3.4 (dual: snub square) | p4 | pentagon; 2 shape params; edge orbits S, J, J; 4 aspects |
| `ih29-p4g-pentagon` | IH29 | Cairo V3.3.4.3.4 (dual: snub square) | p4g | pentagon; Klein-paired base orbit (straight edge) + J orbit; 1 shape param; 4 aspects; isohedral variant — deliberate edge deformation, not a pentagon type |
| `ih30-p31m-quadrilateral` | IH30 | V3.4.6.4 (dual: rhombitrihexagonal) | p31m | quadrilateral; 1 shape param; edge orbits J, I, I; 6 aspects |
| `ih31-p6-quadrilateral` | IH31 | V3.4.6.4 (dual: rhombitrihexagonal) | p6 | quadrilateral; no shape freedom (np=0); edge orbits J, J; 6 aspects |
| `ih32-p6m-quadrilateral` | IH32 | V3.4.6.4 (dual: rhombitrihexagonal) | p6m | quadrilateral; no shape freedom (np=0); edge orbits I, I; 6 aspects |
| `ih33-p3-quadrilateral` | IH33 | V3.6.3.6 (dual: trihexagonal) | p3 | quadrilateral; no shape freedom (np=0); edge orbits J, J; 3 aspects |
| `ih34-p6-quadrilateral` | IH34 | V3.6.3.6 (dual: trihexagonal) | p6 | quadrilateral; no shape freedom (np=0); edge orbits J; 3 aspects |
| `ih36-p31m-quadrilateral` | IH36 | V3.6.3.6 (dual: trihexagonal) | p31m | quadrilateral; no shape freedom (np=0); edge orbits J; 3 aspects |
| `ih37-p6m-quadrilateral` | IH37 | V3.6.3.6 (dual: trihexagonal) | p6m | quadrilateral; no shape freedom (np=0); edge orbits I; 3 aspects |
| `ih38-p31m-triangle` | IH38 | V3.12.12 (dual: truncated hexagonal) | p31m | triangle; no shape freedom (np=0); edge orbits J, I; 6 aspects |
| `ih39-p6-triangle` | IH39 | V3.12.12 (dual: truncated hexagonal) | p6 | triangle; no shape freedom (np=0); edge orbits J, S; 6 aspects |
| `ih40-p6m-triangle` | IH40 | V3.12.12 (dual: truncated hexagonal) | p6m | triangle; no shape freedom (np=0); edge orbits I, I; 6 aspects |
| `ih41-p1-quadrilateral` | IH41 | V4.4.4.4 (dual: square) | p1 | quadrilateral; 2 shape params; edge orbits J, J; 1 aspect |
| `ih42-pm-quadrilateral` | IH42 | V4.4.4.4 (dual: square) | pm | quadrilateral; 2 shape params; edge orbits J, I, I; 2 aspects |
| `ih43-pg-quadrilateral` | IH43 | V4.4.4.4 (dual: square) | pg | quadrilateral; 2 shape params; edge orbits J, J; 2 aspects |
| `ih44-pg-quadrilateral` | IH44 | V4.4.4.4 (dual: square) | pg | quadrilateral; 2 shape params; edge orbits J, J; 2 aspects |
| `ih45-cm-quadrilateral` | IH45 | V4.4.4.4 (dual: square) | cm | quadrilateral; 2 shape params; edge orbits J, I, I; 2 aspects |
| `ih46-p2-quadrilateral` | IH46 | V4.4.4.4 (dual: square) | p2 | quadrilateral; 4 shape params; edge orbits S, S, S, S; 2 aspects |
| `ih47-p2-quadrilateral` | IH47 | V4.4.4.4 (dual: square) | p2 | quadrilateral; 2 shape params; edge orbits J, S, S; 2 aspects |
| `ih49-pmg-quadrilateral` | IH49 | V4.4.4.4 (dual: square) | pmg | quadrilateral; 3 shape params; edge orbits I, S, I, S; 4 aspects |
| `ih50-pmg-quadrilateral` | IH50 | V4.4.4.4 (dual: square) | pmg | quadrilateral; 2 shape params; edge orbits J, I, S; 4 aspects |
| `ih51-pgg-quadrilateral` | IH51 | V4.4.4.4 (dual: square) | pgg | quadrilateral; 3 shape params; edge orbits J, S, S; 4 aspects |
| `ih52-pgg-quadrilateral` | IH52 | V4.4.4.4 (dual: square) | pgg | quadrilateral; 1 shape param; edge orbits J, J; 4 aspects |
| `ih53-pgg-quadrilateral` | IH53 | V4.4.4.4 (dual: square) | pgg | quadrilateral; 3 shape params; edge orbits J, S, S; 4 aspects |
| `ih54-cmm-quadrilateral` | IH54 | V4.4.4.4 (dual: square) | cmm | quadrilateral; 2 shape params; edge orbits I, I, I, S; 4 aspects |
| `ih55-p4-quadrilateral` | IH55 | V4.4.4.4 (dual: square) | p4 | quadrilateral; no shape freedom (np=0); edge orbits J, J; 4 aspects |
| `ih56-p4g-quadrilateral` | IH56 | V4.4.4.4 (dual: square) | p4g | quadrilateral; 1 shape param; edge orbits J, I, I; 8 aspects |
| `ih57-p2-quadrilateral` | IH57 | V4.4.4.4 (dual: square) | p2 | quadrilateral; 2 shape params; edge orbits S, S; 1 aspect |
| `ih58-pmg-quadrilateral` | IH58 | V4.4.4.4 (dual: square) | pmg | quadrilateral; 2 shape params; edge orbits S, I; 2 aspects |
| `ih59-pgg-quadrilateral` | IH59 | V4.4.4.4 (dual: square) | pgg | quadrilateral; 1 shape param; edge orbits J; 2 aspects |
| `ih61-p4-quadrilateral` | IH61 | V4.4.4.4 (dual: square) | p4 | quadrilateral; no shape freedom (np=0); edge orbits J; 2 aspects |
| `ih62-p4-quadrilateral` | IH62 | V4.4.4.4 (dual: square) | p4 | quadrilateral; no shape freedom (np=0); edge orbits S; 1 aspect |
| `ih64-pm-quadrilateral` | IH64 | V4.4.4.4 (dual: square) | pm | quadrilateral; 1 shape param; edge orbits U, I; 1 aspect |
| `ih66-pmg-quadrilateral` | IH66 | V4.4.4.4 (dual: square) | pmg | quadrilateral; 1 shape param; edge orbits U, S; 2 aspects |
| `ih67-cmm-quadrilateral` | IH67 | V4.4.4.4 (dual: square) | cmm | quadrilateral; 2 shape params; edge orbits S, I, I; 2 aspects |
| `ih68-cm-quadrilateral` | IH68 | V4.4.4.4 (dual: square) | cm | quadrilateral; 1 shape param; edge orbits J; 1 aspect |
| `ih69-pmg-quadrilateral` | IH69 | V4.4.4.4 (dual: square) | pmg | quadrilateral; 2 shape params; edge orbits S, S; 2 aspects |
| `ih71-p4g-quadrilateral` | IH71 | V4.4.4.4 (dual: square) | p4g | quadrilateral; no shape freedom (np=0); edge orbits J; 4 aspects |
| `ih72-pmm-quadrilateral` | IH72 | V4.4.4.4 (dual: square) | pmm | quadrilateral; 1 shape param; edge orbits I, I; 1 aspect |
| `ih73-p4g-quadrilateral` | IH73 | V4.4.4.4 (dual: square) | p4g | quadrilateral; no shape freedom (np=0); edge orbits U; 2 aspects |
| `ih74-cmm-quadrilateral` | IH74 | V4.4.4.4 (dual: square) | cmm | quadrilateral; 1 shape param; edge orbits S; 1 aspect |
| `ih76-p4m-quadrilateral` | IH76 | V4.4.4.4 (dual: square) | p4m | quadrilateral; no shape freedom (np=0); edge orbits I; 1 aspect |
| `ih77-p6m-triangle` | IH77 | V4.6.12 (dual: truncated trihexagonal) | p6m | triangle; no shape freedom (np=0); edge orbits I, I, I; 12 aspects |
| `ih78-cmm-triangle` | IH78 | V4.8.8 (dual: truncated square) | cmm | triangle; 1 shape param; edge orbits I, S, I; 4 aspects |
| `ih79-p4-triangle` | IH79 | V4.8.8 (dual: truncated square) | p4 | triangle; no shape freedom (np=0); edge orbits J, S; 4 aspects |
| `ih81-p4g-triangle` | IH81 | V4.8.8 (dual: truncated square) | p4g | triangle; no shape freedom (np=0); edge orbits J, I; 8 aspects |
| `ih82-p4m-triangle` | IH82 | V4.8.8 (dual: truncated square) | p4m | triangle; no shape freedom (np=0); edge orbits I, I; 4 aspects |
| `ih83-cm-triangle` | IH83 | V6.6.6 (dual: hexagonal) | cm | triangle; 1 shape param; edge orbits J, I; 2 aspects |
| `ih84-p2-triangle` | IH84 | V6.6.6 (dual: hexagonal) | p2 | triangle; 2 shape params; edge orbits S, S, S; 2 aspects |
| `ih85-pmg-triangle` | IH85 | V6.6.6 (dual: hexagonal) | pmg | triangle; 2 shape params; edge orbits I, S, S; 4 aspects |
| `ih86-pgg-triangle` | IH86 | V6.6.6 (dual: hexagonal) | pgg | triangle; 1 shape param; edge orbits J, S; 4 aspects |
| `ih88-p6-triangle` | IH88 | V6.6.6 (dual: hexagonal) | p6 | triangle; no shape freedom (np=0); edge orbits J, S; 6 aspects |
| `ih90-p6-triangle` | IH90 | V6.6.6 (dual: hexagonal) | p6 | triangle; no shape freedom (np=0); edge orbits S; 2 aspects |
| `ih91-cmm-triangle` | IH91 | V6.6.6 (dual: hexagonal) | cmm | triangle; 1 shape param; edge orbits S, I; 2 aspects |
| `ih93-p6m-triangle` | IH93 | V6.6.6 (dual: hexagonal) | p6m | triangle; no shape freedom (np=0); edge orbits I; 2 aspects |

All 81 are 1-isohedral realizations pinned at exact rational parameter
values (the fitted records are `Q(√3)` coefficient sets; 26 of them have
np=0 — no shape parameters at all, the vertex set itself is pinned exact;
IH10 was the first); the engine
also accepts arbitrary float parameters — off-default floats are
quantized to the 2⁻²⁰ grid and handled exactly there
(`engine.rs::resolve_params`).
Every card carries a Laves secondary (the isohedral-variants section of
the Duals & variants tab); the family never touches the Wallpaper tab.
The nine pentagon templates (IH21–IH29) sit on their fitted topologies
— IH27/IH29 on the Cairo net — and are isohedral variants: deliberate
edge deformations, not pentagon types. The edge
waviness (curved/notched per-orbit edge polylines, the base edge
staying straight) is a deliberate deformation of the underlying
IH27/IH29 incidence structure.

## Per-tiling documents

- [`ih1-p1-hexagon`](../tilings/ih1-p1-hexagon.md) — IH1, p1, generic hexagon on the 6³ net
- [`ih2-pg-hexagon`](../tilings/ih2-pg-hexagon.md) — IH2, pg, hexagon on the rectangular lattice
- [`ih3-pg-hexagon`](../tilings/ih3-pg-hexagon.md) — IH3, pg, hexagon on the rectangular lattice
- [`ih4-p2-hexagon`](../tilings/ih4-p2-hexagon.md) — IH4, p2, hexagon on the rectangular lattice
- [`ih5-pgg-hexagon`](../tilings/ih5-pgg-hexagon.md) — IH5, pgg, hexagon on the rectangular lattice
- [`ih6-pgg-hexagon`](../tilings/ih6-pgg-hexagon.md) — IH6, pgg, U/J hexagon on the 6³ net
- [`ih7-p3-hexagon`](../tilings/ih7-p3-hexagon.md) — IH7, p3, showpiece hexagon in Q(√3)
- [`ih8-p2-hexagon`](../tilings/ih8-p2-hexagon.md) — IH8, p2, hexagon on the centered lattice
- [`ih9-pgg-hexagon`](../tilings/ih9-pgg-hexagon.md) — IH9, pgg, hexagon on the rectangular lattice
- [`ih10-p3-hexagon`](../tilings/ih10-p3-hexagon.md) — IH10, p3, the regular hexagon on the 6³ net (np=0; variant J arc)
- [`ih11-p6-hexagon`](../tilings/ih11-p6-hexagon.md) — IH11, p6, hexagon on the hexagonal lattice (np=0)
- [`ih12-cm-hexagon`](../tilings/ih12-cm-hexagon.md) — IH12, cm, hexagon on the centered lattice
- [`ih13-pmg-hexagon`](../tilings/ih13-pmg-hexagon.md) — IH13, pmg, hexagon on the rectangular lattice
- [`ih14-cm-hexagon`](../tilings/ih14-cm-hexagon.md) — IH14, cm, hexagon on the centered lattice
- [`ih15-pmg-hexagon`](../tilings/ih15-pmg-hexagon.md) — IH15, pmg, hexagon on the rectangular lattice
- [`ih16-p31m-hexagon`](../tilings/ih16-p31m-hexagon.md) — IH16, p31m, hexagon on the hexagonal lattice
- [`ih17-cmm-hexagon`](../tilings/ih17-cmm-hexagon.md) — IH17, cmm, hexagon on the centered lattice
- [`ih18-p31m-hexagon`](../tilings/ih18-p31m-hexagon.md) — IH18, p31m, hexagon on the hexagonal lattice (np=0)
- [`ih20-p6m-hexagon`](../tilings/ih20-p6m-hexagon.md) — IH20, p6m, hexagon on the hexagonal lattice (np=0)
- [`ih21-p6-pentagon`](../tilings/ih21-p6-pentagon.md) — IH21, p6, pentagon on the hexagonal lattice
- [`ih22-cm-pentagon`](../tilings/ih22-cm-pentagon.md) — IH22, cm, pentagon on the centered lattice
- [`ih23-p2-pentagon`](../tilings/ih23-p2-pentagon.md) — IH23, p2, pentagon on the centered lattice
- [`ih24-pmg-pentagon`](../tilings/ih24-pmg-pentagon.md) — IH24, pmg, pentagon on the rectangular lattice
- [`ih25-pgg-pentagon`](../tilings/ih25-pgg-pentagon.md) — IH25, pgg, pentagon on the rectangular lattice
- [`ih26-cmm-pentagon`](../tilings/ih26-cmm-pentagon.md) — IH26, cmm, pentagon on the centered lattice
- [`ih27-pgg-pentagon`](../tilings/ih27-pgg-pentagon.md) — IH27, pgg, pentagon on the Cairo net
- [`ih28-p4-pentagon`](../tilings/ih28-p4-pentagon.md) — IH28, p4, pentagon on the square lattice
- [`ih29-p4g-pentagon`](../tilings/ih29-p4g-pentagon.md) — IH29, p4g, pentagon with a straight base edge
- [`ih30-p31m-quadrilateral`](../tilings/ih30-p31m-quadrilateral.md) — IH30, p31m, quadrilateral on the hexagonal lattice
- [`ih31-p6-quadrilateral`](../tilings/ih31-p6-quadrilateral.md) — IH31, p6, quadrilateral on the hexagonal lattice (np=0)
- [`ih32-p6m-quadrilateral`](../tilings/ih32-p6m-quadrilateral.md) — IH32, p6m, quadrilateral on the hexagonal lattice (np=0)
- [`ih33-p3-quadrilateral`](../tilings/ih33-p3-quadrilateral.md) — IH33, p3, quadrilateral on the hexagonal lattice (np=0)
- [`ih34-p6-quadrilateral`](../tilings/ih34-p6-quadrilateral.md) — IH34, p6, quadrilateral on the hexagonal lattice (np=0)
- [`ih36-p31m-quadrilateral`](../tilings/ih36-p31m-quadrilateral.md) — IH36, p31m, quadrilateral on the hexagonal lattice (np=0)
- [`ih37-p6m-quadrilateral`](../tilings/ih37-p6m-quadrilateral.md) — IH37, p6m, quadrilateral on the hexagonal lattice (np=0)
- [`ih38-p31m-triangle`](../tilings/ih38-p31m-triangle.md) — IH38, p31m, triangle on the hexagonal lattice (np=0)
- [`ih39-p6-triangle`](../tilings/ih39-p6-triangle.md) — IH39, p6, triangle on the hexagonal lattice (np=0)
- [`ih40-p6m-triangle`](../tilings/ih40-p6m-triangle.md) — IH40, p6m, triangle on the hexagonal lattice (np=0)
- [`ih41-p1-quadrilateral`](../tilings/ih41-p1-quadrilateral.md) — IH41, p1, quadrilateral on the rectangular lattice
- [`ih42-pm-quadrilateral`](../tilings/ih42-pm-quadrilateral.md) — IH42, pm, quadrilateral on the rectangular lattice
- [`ih43-pg-quadrilateral`](../tilings/ih43-pg-quadrilateral.md) — IH43, pg, quadrilateral on the rectangular lattice
- [`ih44-pg-quadrilateral`](../tilings/ih44-pg-quadrilateral.md) — IH44, pg, quadrilateral on the rectangular lattice
- [`ih45-cm-quadrilateral`](../tilings/ih45-cm-quadrilateral.md) — IH45, cm, quadrilateral on the centered lattice
- [`ih46-p2-quadrilateral`](../tilings/ih46-p2-quadrilateral.md) — IH46, p2, quadrilateral on the oblique lattice
- [`ih47-p2-quadrilateral`](../tilings/ih47-p2-quadrilateral.md) — IH47, p2, quadrilateral on the rectangular lattice
- [`ih49-pmg-quadrilateral`](../tilings/ih49-pmg-quadrilateral.md) — IH49, pmg, quadrilateral on the rectangular lattice
- [`ih50-pmg-quadrilateral`](../tilings/ih50-pmg-quadrilateral.md) — IH50, pmg, quadrilateral on the rectangular lattice
- [`ih51-pgg-quadrilateral`](../tilings/ih51-pgg-quadrilateral.md) — IH51, pgg, quadrilateral on the rectangular lattice
- [`ih52-pgg-quadrilateral`](../tilings/ih52-pgg-quadrilateral.md) — IH52, pgg, quadrilateral on the rectangular lattice
- [`ih53-pgg-quadrilateral`](../tilings/ih53-pgg-quadrilateral.md) — IH53, pgg, quadrilateral on the rectangular lattice
- [`ih54-cmm-quadrilateral`](../tilings/ih54-cmm-quadrilateral.md) — IH54, cmm, quadrilateral on the centered lattice
- [`ih55-p4-quadrilateral`](../tilings/ih55-p4-quadrilateral.md) — IH55, p4, quadrilateral on the square lattice (np=0)
- [`ih56-p4g-quadrilateral`](../tilings/ih56-p4g-quadrilateral.md) — IH56, p4g, quadrilateral on the square lattice
- [`ih57-p2-quadrilateral`](../tilings/ih57-p2-quadrilateral.md) — IH57, p2, quadrilateral on the rectangular lattice
- [`ih58-pmg-quadrilateral`](../tilings/ih58-pmg-quadrilateral.md) — IH58, pmg, quadrilateral on the rectangular lattice
- [`ih59-pgg-quadrilateral`](../tilings/ih59-pgg-quadrilateral.md) — IH59, pgg, quadrilateral on the rectangular lattice
- [`ih61-p4-quadrilateral`](../tilings/ih61-p4-quadrilateral.md) — IH61, p4, quadrilateral on the square lattice (np=0)
- [`ih62-p4-quadrilateral`](../tilings/ih62-p4-quadrilateral.md) — IH62, p4, quadrilateral on the square lattice (np=0)
- [`ih64-pm-quadrilateral`](../tilings/ih64-pm-quadrilateral.md) — IH64, pm, quadrilateral on the rectangular lattice
- [`ih66-pmg-quadrilateral`](../tilings/ih66-pmg-quadrilateral.md) — IH66, pmg, quadrilateral on the rectangular lattice
- [`ih67-cmm-quadrilateral`](../tilings/ih67-cmm-quadrilateral.md) — IH67, cmm, quadrilateral on the centered lattice
- [`ih68-cm-quadrilateral`](../tilings/ih68-cm-quadrilateral.md) — IH68, cm, quadrilateral on the centered lattice
- [`ih69-pmg-quadrilateral`](../tilings/ih69-pmg-quadrilateral.md) — IH69, pmg, quadrilateral on the rectangular lattice
- [`ih71-p4g-quadrilateral`](../tilings/ih71-p4g-quadrilateral.md) — IH71, p4g, quadrilateral on the square lattice (np=0)
- [`ih72-pmm-quadrilateral`](../tilings/ih72-pmm-quadrilateral.md) — IH72, pmm, quadrilateral on the rectangular lattice
- [`ih73-p4g-quadrilateral`](../tilings/ih73-p4g-quadrilateral.md) — IH73, p4g, quadrilateral on the square lattice (np=0)
- [`ih74-cmm-quadrilateral`](../tilings/ih74-cmm-quadrilateral.md) — IH74, cmm, quadrilateral on the centered lattice
- [`ih76-p4m-quadrilateral`](../tilings/ih76-p4m-quadrilateral.md) — IH76, p4m, quadrilateral on the square lattice (np=0)
- [`ih77-p6m-triangle`](../tilings/ih77-p6m-triangle.md) — IH77, p6m, triangle on the hexagonal lattice (np=0)
- [`ih78-cmm-triangle`](../tilings/ih78-cmm-triangle.md) — IH78, cmm, triangle on the centered lattice
- [`ih79-p4-triangle`](../tilings/ih79-p4-triangle.md) — IH79, p4, triangle on the square lattice (np=0)
- [`ih81-p4g-triangle`](../tilings/ih81-p4g-triangle.md) — IH81, p4g, triangle on the square lattice (np=0)
- [`ih82-p4m-triangle`](../tilings/ih82-p4m-triangle.md) — IH82, p4m, triangle on the square lattice (np=0)
- [`ih83-cm-triangle`](../tilings/ih83-cm-triangle.md) — IH83, cm, triangle on the centered lattice
- [`ih84-p2-triangle`](../tilings/ih84-p2-triangle.md) — IH84, p2, triangle on the centered lattice
- [`ih85-pmg-triangle`](../tilings/ih85-pmg-triangle.md) — IH85, pmg, triangle on the rectangular lattice
- [`ih86-pgg-triangle`](../tilings/ih86-pgg-triangle.md) — IH86, pgg, triangle on the rectangular lattice
- [`ih88-p6-triangle`](../tilings/ih88-p6-triangle.md) — IH88, p6, triangle on the hexagonal lattice (np=0)
- [`ih90-p6-triangle`](../tilings/ih90-p6-triangle.md) — IH90, p6, triangle on the hexagonal lattice (np=0)
- [`ih91-cmm-triangle`](../tilings/ih91-cmm-triangle.md) — IH91, cmm, triangle on the centered lattice
- [`ih93-p6m-triangle`](../tilings/ih93-p6m-triangle.md) — IH93, p6m, triangle on the hexagonal lattice (np=0)

## Build arcs

### 1. Isohedral (IH) generator + five showcase instances ✅ (M162)

- **Motif:** Grünbaum–Shephard's IH1–IH93 monohedral tiling types realized as incidence symbols (tile symbol + adjacency symbol) over their topologies, with shaped edges as exact per-orbit polylines so tiles stay polygons and the coverage contracts hold (`ih1-p1-hexagon`, `ih6-pgg-hexagon`, `ih7-p3-hexagon`, `ih27-pgg-pentagon`, `ih29-p4g-pentagon`; family isohedral; M162 — PROPOSED.md §13, the "Escher arc"; Isohedral primary / Laves secondary on the two pentagons (isohedral variants — deliberate edge deformations, not pentagon types)).
- **Key facts:** a Kaplan/Tactile incidence-symbol engine over the 11 Laves topologies — vertex/translation/aspect linear forms as engine data, per-edge (fl, ro) orientation flags, adjacency symbol derived by exact geometric edge matching (BFS-closure verified in the spike, never hand-written); placement T_{a,i,j} = translate(i·t1 + j·t2) ∘ aspects[a] — a search-free (i,j)-box × aspects emission; all geometry in an exact Q(√3) field (canonical re + sq·√3, const-gcd i128 rationals) so one canonical f64 rounding per emitted coordinate makes every shared edge bit-identical, float params quantized to the 2⁻²⁰ grid and handled exactly there. Five instances: IH1 p1 (3×J), IH6 pgg (2×U + 2×J), IH7 p3 (3×J — the Q(√3) record) hexagons on the 6³ net; IH27 pgg, IH29 p4g pentagons on the Cairo net (IH29's Klein-mixed straight edge; D-census asserts ROT 2 + ROFL 2 literally). The arc's hard-won fix (design doc §9.1): the engine initially read Tactile's 2×3 aspect matrix transposed — p1/pgg's symmetric linear parts hide a transposition; p3/p4g rotations exposed it (IH7/29 failed coverage, aspect-symmetry, D-census, shared-edge); fixed against spike2.build_exact + tiling.cpp, first surfaced by the irrational-offset grid. Deviations: IH21 dropped (irreducible decimal coefficients — cannot pin exactly); pentagon_type cross-reference left None (classical 1–15 mapping unverified offline); the IH type number lives in the `method` segment text (`"IH<n> incidence symbol"`) — the cards carry no explicit `isohedral` class field (the face configuration and the symbol are what fit the card); the 1-isohedral fact is documented in this doc and the per-tiling docs. Full technique story — incidence symbols as engine data, the exact Q(√3) field, the single-rounding bit-identity policy, the float-parameter quantization contract, the per-spike and per-instance verification evidence — is told in [docs/isohedral-generator-design.md](../isohedral-generator-design.md), whose §9/§9.1 carry the per-spike and per-instance verification evidence.
