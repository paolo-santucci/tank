# Demosaicing and highlights

Summary: how Ansel chooses a demosaicing method, what RCD needs at tile borders, and what 305 RAW files taught about clipped highlights.

## Demosaicing

- **DEM-1** RCD is the default for Bayer sensors. `manual` [manual: demosaic](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/demosaic.md)
- **DEM-2** The manual's comparison of the alternatives: `manual` [manual: demosaic](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/demosaic.md)

| Method | Strength | Cost |
| --- | --- | --- |
| RCD | Good general result | Default |
| AMaZE | More fine detail | More overshoot; by far the slowest |
| LMMSE | High ISO, moiré | Made for noisy files |
| VNG4 | Smooth, low-frequency areas | Less detail, local colour shifts; no longer recommended in general |
| Dual modes | Blend two methods by local detail | Two passes |
| Passthrough | Monochrome sensors | None |

- **DEM-3** RCD needs a 10-pixel border around each tile, image edge included. Ansel had used less, so zeros reached the output along the tile seams. The correction cost about 4%. `audited` `measured` [note: raw-roi-cfa](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/raw-roi-cfa.md)
- **DEM-4** That fault first looked random: an export changed with whatever had run before it. See [GPU-8](gpu-and-memory.md). `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **DEM-5** The phase of the colour filter array has two parts: the fixed trim of the sensor and the moving offset of the region. An algorithm must handle the shift itself or work relative to its tile. Mixing the two applies the shift twice or drops it. `audited` [note: raw-roi-cfa](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/raw-roi-cfa.md)

## Highlight reconstruction

- **HL-1** Reconstruction runs on white-balanced data, so the three channels clip at different levels. `audited` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **HL-2** Applying a separate floor to each channel prints a magenta cast. Ansel uses one floor that preserves hue, introduced gradually as the clipping levels diverge: from a ratio of 1.25 to 2.0. Real cameras are at about 2 to 2.6. `audited` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **HL-3** A hard threshold prints its own outline in the image. `audited` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **HL-4** The clipping level can be found from the data: look for at least 25 photosites at one filter position holding exactly the maximum value, then set the threshold 0.15% below the lowest plateau. On Olympus ORF files the plateau spreads over 1–2 RAW levels. `audited` `measured` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **HL-5** Synthetic tests with neutral white balance hide the real failures. Judge chroma separately from RMSE. `audited` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **HL-6** Borrowing colour from the surroundings needs a guard, or the colour of a nearby object spreads into the highlight. `audited` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)

The manual's page on highlights describes older methods, and its comparison section recommends harmonic transposition. Prefer the developer note for current behaviour. [manual: highlight-reconstruction](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/highlight-reconstruction.md)

## What it means for Tank

- Tank starts from AMaZE in detail and VNG4 in flat areas, to be confirmed against RCD+VNG4 in M1 ([MVP specification](../../specs/mvp.md)). DEM-2 names the weaknesses to look for: overshoot and cost for AMaZE, colour shifts for VNG4. It contains no measurements, so it does not settle the comparison. `inference`
- Make the required border part of each algorithm's contract, and compare one tile against many (DEM-3). `inference`
- HL-4 can be checked early on E-M1 Mark III files, because the source covers ORF. `inference`
- Include real files with strong white-balance gains in any highlight test (HL-5). `inference`

## Related

[raw-input](raw-input.md), [geometry-and-tiling](geometry-and-tiling.md)
