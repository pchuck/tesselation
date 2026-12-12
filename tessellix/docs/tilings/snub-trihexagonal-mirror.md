# Snub Trihexagonal (3⁴.6, mirror enantiomorph)

`snub-trihexagonal-mirror` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p6` · hexagonal lattice

Uniform tiling 3⁴.6 (snub hexagonal tiling), mirror enantiomorph — hexagons and triangles (p6, chiral).

Catalog type: Archimedean, chiral — mirror image. The exact y → −y reflection of
[`snub-trihexagonal`](snub-trihexagonal.md): the same nine cell polygons
(one hexagon + eight triangles) and lattice basis reflected across the x-axis.
Because the snub tiling's wallpaper group p6 contains no reflections, the two
enantiomorphs are distinct uniform tilings: no rotation-by-multiple-of-60°
composed with a lattice translation maps one onto the other (verified over the
300-candidate p6-motion search; see the module doc in
`crates/tess-tilings/src/families/uniform/archimedean.rs`). The reflected
lattice basis has determinant −7√3/2 (the original basis is +7√3/2); the area
identity Σ cell areas = |det| holds on absolute values.

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Original enantiomorph: [docs/tilings/snub-trihexagonal.md](snub-trihexagonal.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling snub-trihexagonal-mirror --mode proto --out snub-trihexagonal-mirror.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*