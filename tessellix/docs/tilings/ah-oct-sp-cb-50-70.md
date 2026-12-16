# Extended-ray Hankin θ-field on the spaced octagon checkerboard (50/70)

`ah-oct-sp-cb-50-70` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

The 4.8.8 octagon grid **laid out at pitch p = L + g** (L = 1+√2, interstitial gap band g = 0.25) and **two-colored by `(m + n) mod 2`** — the spaced sibling of the landed checkerboard [`ah-oct-50-70`](ah-oct-50-70.md). The gap bands open silent corridors between the octagons into which the octagons' extended rays cross; the bands carry no rays of their own. Class-0 octagons fire at engine field angle θe = 50° (Kaplan contact θK = 40°), class-1 at θe = 70° (θK = 20°), δ = 0. Every band X-crossing of a mixed edge pairing realizes the extended-field X-law area A(50,70) = g²/(cot 50° + cot 70°) = 0.051950432635066 — 4/4 four-gon kites matched, same-pair predictions 0.

## Specification

- **Substrate.** The checkerboard substrate of [`ah-oct-50-70`](ah-oct-50-70.md) re-pitched: octagon centers on the square lattice of pitch p = 1+√2+0.25 instead of L = 1+√2, leaving a 0.25-wide silent band along every substrate edge. Class-0/class-1 tables are the landed card's octagons re-positioned on the pitch-p grid.
- **Period cell.** ⟨(2p, 0), (p, p)⟩, |det| = 2p² = 14.196067811865474 — the parity cell of the pitch-p checkerboard (both basis vectors have even coordinate-sum in octagon-grid units). The lattice is **square**: ⟨(2p,0),(p,p)⟩ contains the orthogonal equal-length basis ⟨(p,p),(p,−p)⟩.
- **X-law kites.** The gap band's X-crossings close at exactly the extended-field law: each mixed-pairing crossing kite has area A(θa,θb) = g²/(cot θa + cot θb). Corner histogram {4-gon ×4, 8-gon ×10, 16-gon ×2}; sixteen orbit faces per cell; Σ orbit areas = |det| (rel 1.001e-15 ≈ 8 ulp, recorded honestly).
- **Symmetry (p4m — measured, not analytic).** The gap band shifts the axis mirror cosets off the landed card's (k+½)L positions to **(k+½)p − g/2**, and the diagonal families sit at **y − x ≡ 0** and **x + y ≡ −g (mod p)**. The quarter-turn centers ((k+½)p − g/2, (m+½)p − g/2) lie on **all four** mirror families — mirror∘mirror = 4-fold, the p4m signature (not p4g) — with half-turns additionally at the edge-midpoint coset (ip − g/2, jp − g/2). The translation lattice is exactly the construction lattice: the finer candidates τ(p,0), τ(0,p), τ(p/2,±p/2) all measure FALSE (composing an axis mirror with τ(p,p) yields a glide, not a new mirror, so the band closes no finer translations).

## Verification

- Orbit census: **16 orbit faces**, COMPLETE global greedy pairing at the default closing patch k = 3; Σ = |det| to 1.001e-15 relative; corner histogram pinned.
- X-law inventory: all four four-gons match A(50,70) to ≤ 2.9e-15 absolute (kit `spaced_x_law_kite_inventory`).
- **Measured symmetry** (kit `measured_symmetry_sp_cb_is_p4m`): exact analytic mirror/rotation/translation candidates re-verified live against the orbit-face set with the calibrated face-set matcher (16/16 calibration on a synthetic p4m ornament and on the landed checkerboard); negative controls include the landed card's unshifted axis coset (off by g/2 — FALSE) and the +g diagonal coset (FALSE).
- Never-clean @60: δ=60 Fill **refuses** at the honest odd-degree gate (1744 odd-degree vertices in the 10×10 view; kit `spaced_cards_refuse_delta60_fill`).
- Determinism: two renders byte-identical; SVG byte length 137185 and FNV-1a-64 0x7b258f4bfc91251a pinned (kit `spaced_determinism_byte_and_fnv_pins`).
- Distinctness: vs the tri sibling 0.8551, vs the landed checkerboard 0.9308, vs the column card inside its declared corridor at θa = 57°/θb = 68° — [`ah-oct-col-50-70`](ah-oct-col-50-70.md) at `--param theta_a=57 --param theta_b=68` (the 2026-12-16 slider narrowing retired the former (45, 65) probe — the removed `ah-oct-col-45-65` register's geometry stays at engine level) — 0.9+ (480 px raster; kit `spaced_distinctness_matrix`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3(b) creative composition: the **spacing** parameter g = 0.25 inserted into the landed checkerboard's substrate (USER DIRECTIVE #3, 2026-12-05 — "implement the most promising candidates", the INTER-02 spaced-kernel line) — a re-pitch of existing substrate + engine machinery (`hankin::build_cells_ray_lines`), not a published construction. The measured p4m-with-shifted-cosets verdict (the gap band moving the axis mirrors by exactly g/2 while preserving the full square group) is the card's own contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Unspaced sibling: [`ah-oct-50-70`](ah-oct-50-70.md) · tri-color spaced sibling: [`ah-oct-sp-tri-50-70-50p0001`](ah-oct-sp-tri-50-70-50p0001.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-sp-cb-50-70 --mode pattern --out ah-oct-sp-cb-50-70.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*