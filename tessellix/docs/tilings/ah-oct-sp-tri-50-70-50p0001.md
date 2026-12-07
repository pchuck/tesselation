# Extended-ray Hankin θ-field on the spaced octagon tricolor kernel (50/70/50.0001)

`ah-oct-sp-tri-50-70-50p0001` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `cm` · centered lattice

The spaced 4.8.8 octagon grid (pitch p = L + g, L = 1+√2, gap band g = 0.25) **3-colored by the proper coloring c(m,n) = (m+2n) mod 3** — the spaced sibling of the tricolor kernel, whose ⟨(3,0),(1,1)⟩ period equals the unspaced grid's (derived + uniqueness-proven in INTER-11 §1). Period cell ⟨(3p, 0), (p, p)⟩, |det| = 3p² = 21.294101717798212, carrying the coset reps (0,0), (1,0), (0,1). Classes fire θe = 50° / 70° / 50.0001° (θK 40° / 20° / 39.9999°).

**The ε-split, stated honestly:** the exact register (50,70,50) refuses at every gate (exact-angle-equality degeneracy at the class-0/class-2 midpoints), while splitting class 2 by 10⁻⁴ degrees closes at the DEFAULT gate k = 3 — the card is a tricolor-ARRANGED register whose third field is a measurement-scale perturbation of the first.

## Specification

- **Substrate.** The tricolor substrate of the AH-θ tricolor series re-pitched to p = 1+√2+0.25 with silent 0.25 gap bands; the spaced grid's tricolor kernel ⟨(3,0),(1,1)⟩ equals the unspaced grid's.
- **Period cell.** ⟨(3p, 0), (p, p)⟩, |det| = 3p²; the octagon-center lattice {(x,y)p : x ≡ y (mod 3)} re-based on the diagonal axes is ⟨(p,p),(3p,−3p)⟩ + center (2p,−p) — **centered rectangular**, and NOT primitive-rectangular on the mirror axes ((p,−p) requires the non-integer coefficient a = 2/3).
- **X-law kites.** Six four-gon faces realize the three mixed-pair X-law areas in exactly 2+2+2 ownership: A(50,70) = 0.051950432635066, A(70,50.0001) = 0.051950561065572, A(50,50.0001) = 0.037242365771396 (same-pair predictions 0, 6/6 matched). Corner histogram {4-gon ×6, 8-gon ×15, 16-gon ×3} — a 3×16-gon core (Σ 11.362, 53.4% of the cell); twenty-four orbit faces; Σ orbit areas = |det| (rel 3.337e-16, within 2 ulp).
- **Symmetry (cm — measured, not analytic).** The tricolor θ-assignment breaks the substrate's D4 down to a **single mirror family**, lines **x + y ≡ −g (mod p)** (directed (1,−1), normal (1,1)/√2, spacing p; the ±45°/±135° candidate encodings are the double-cover of one family). Rotations measure ZERO (0/45 pair-solved half-turn candidates, 0/43 quarter-turn, 0/192 half-lattice-shift candidates — the perpendicular y − x ≡ 0 diagonal family that gives the checkerboard card its p4m is destroyed by the third color class). Translations = the construction lattice exactly — τ(p,0), τ(0,p), τ(p,−p), τ(p/2,±p/2) all FALSE — including the centering vector (2p,−p). Point group m on a centered-rectangular lattice is wallpaper group **cm**: the mirror generates the cm glide by composition with the centering translation (glide length 3p/√2 along the mirror line).

## Verification

- Orbit census: **24 orbit faces**, COMPLETE global greedy pairing at the default gate k = 3; Σ = |det| to 3.337e-16 relative; corner histogram pinned.
- X-law inventory: 6/6 four-gons match the three mixed-pair predictions to ≤ 4.9e-15 absolute, ownership exactly {A(50,70)×2, A(70,50.0001)×2, A(50,50.0001)×2} (kit `spaced_x_law_kite_inventory`).
- **Measured symmetry** (kit `measured_symmetry_sp_tri_is_cm`): exact analytic candidates re-verified live — two lines of the single mirror family plus the −45° re-encoding TRUE; wrong coset, half-spacing, and the whole perpendicular direction FALSE; rotations FALSE at four centers; the centering translation (2p,−p) TRUE, the finer candidates FALSE.
- Never-clean @60: δ=60 Fill **refuses** at the honest odd-degree gate (1754 odd-degree vertices in the 10×10 view; kit `spaced_cards_refuse_delta60_fill`).
- Determinism: two renders byte-identical; SVG byte length 135584 and FNV-1a-64 0xd907d40f494b1358 pinned (kit `spaced_determinism_byte_and_fnv_pins`).
- Distinctness: vs the cb sibling 0.8551, vs the landed checkerboard 0.9254 (480 px raster; kit `spaced_distinctness_matrix`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3(b) creative composition: the **spacing** parameter g = 0.25 applied to the tricolor kernel arrangement (USER DIRECTIVE #3, 2026-12-05), composed from the INTER-11 §1 tricolor-kernel derivation and the M295 extended-ray machinery (`hankin::build_cells_ray_lines`) — the ε-split register (50/70/50.0001) is inherited from the tricolor series' honest-refusal finding. The measured cm verdict — a ONE-mirror-family group on the centered-rectangular lattice, the first cm card in the extended-ray octagon register — is the card's own contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Checkerboard spaced sibling: [`ah-oct-sp-cb-50-70`](ah-oct-sp-cb-50-70.md) · unspaced tricolor precedent: the `ah-3col-*` / `ah-check-*` series
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-sp-tri-50-70-50p0001 --mode pattern --out ah-oct-sp-tri-50-70-50p0001.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*