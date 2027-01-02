# Geometry, regions and tiling

Summary: how regions of interest travel through the pipeline, which kernels to use, and why tiles cause differences that look like GPU bugs.

## Regions of interest

- **GEO-1** Two passes plan the geometry. A forward pass computes the full output size of each stage; a backward pass computes the smallest input each stage needs. `dev-note` [note: resizing-scaling](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/resizing-scaling.md)
- **GEO-2** The preview is resampled early and runs at reduced size. Export runs at full size and resamples at the end. Filters that read neighbours therefore cannot match exactly. `dev-note` `author` [note: resizing-scaling](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/resizing-scaling.md) [article: troubleshooting-color](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/troubleshooting-color.md)
- **GEO-3** Geometry copied into a stage when it was created became stale, and only export showed the error (issue 967). Derive it during planning. `audited` [note: raw-roi-cfa](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/raw-roi-cfa.md)
- **GEO-4** Coordinate conversion between the screen and the RAW image belongs in one interface, computed before rendering. Ansel had copies in many modules. `author` [article: complete-pipeline-overhaul](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/complete-pipeline-overhaul/index.md)

## Interpolation

- **GEO-5** The pipeline kernel is Mitchell–Netravali with B = C = 1/3. Lanczos was removed because of halos and overshoot in alpha. `audited` [note: interpolation](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/interpolation.md)
- **GEO-6** Use bilinear interpolation for premultiplied mattes. `audited` [note: interpolation](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/interpolation.md)
- **GEO-7** An unknown kernel name in the settings falls back to the default without a message. `audited` [note: interpolation](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/interpolation.md)

The manual still describes Lanczos as the default for scaling. It is out of date. [manual: processing](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/processing.md)

## Tiling

- **GEO-8** Align tiles to every period in play: the filter array, the algorithm's own grid and the device. `audited` [note: raw-roi-cfa](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/raw-roi-cfa.md)
- **GEO-9** Recount the tiles after rounding their size to the alignment. `audited` [note: raw-roi-cfa](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/raw-roi-cfa.md)
- **GEO-10** An apparent CPU and GPU mismatch is often a dependence on the tile grid. To separate the two, run the same device twice with different memory limits. `audited` [note: raw-roi-cfa](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/raw-roi-cfa.md)
- **GEO-11** Compare buffers before dithering. Error diffusion carries a tiny difference along the whole row, so an 8-bit file differs in many pixels for a rounding error. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)

## What it means for Tank

- Each algorithm should declare its border, alignment and memory use as data that the planner reads. `inference`
- Add a test that renders the same image untiled and with two tile sizes, on the CPU reference first (GEO-10). `inference`
- State in the interface that a reduced preview of a local filter is approximate, and offer 1:1 (GEO-2). `inference`

## Related

[demosaic-and-highlights](demosaic-and-highlights.md), [pipeline-cache](pipeline-cache.md), [gpu-and-memory](gpu-and-memory.md)
