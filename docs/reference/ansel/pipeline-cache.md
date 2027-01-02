# Pipeline cache

Summary: Ansel stores the output of each stage under a hash of everything it depends on. The rules below come mostly from cases where the hash was wrong.

## Model

- **CACHE-1** The hash is the contract. Whoever knows the hash of a stage can read its output from any thread, without knowing which run produced it. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-2** Hashes are computed for the whole chain before any pixel is processed. History, regions and buffer formats are settled first. `author` [article: complete-pipeline-overhaul](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/complete-pipeline-overhaul/index.md)
- **CACHE-3** One cache serves the preview, the main view, thumbnails and export, so an export can reuse early stages already computed on screen. `author` `audited` [article: complete-pipeline-overhaul](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/complete-pipeline-overhaul/index.md) [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)

## What goes in the key

- **CACHE-4** Include every input the computation reads. Dithering read the output format from the pipeline, outside the key: a JPEG and a 16-bit TIFF got the same key for different pixels. `audited` `measured` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-5** Settings of the interface that change pixels, such as clipping overlays, belong in the key too. Marking a stage as not cacheable did not refresh the image. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-6** Exclude anything that exists only at run time. An instance counter in the key made every stage run again each time the user came back to the image. `audited` `measured` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-7** The test for both errors: would two sessions, with the same image and the same history, compute the same key? `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-8** Intermediate results inside a stage need a key of what lies upstream, not the full key, which changes at every step of a slider. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-9** A value must survive a step and its reverse. A slider that returned one rounding unit away from its start missed the cache: 9243 of 15 003 tested returns differed before the fix, none after. `audited` `measured` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)

## Display

- **CACHE-10** Show the last published image, not the one being planned. Looking up the planned key during a drag finds nothing and the view flickers. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-11** Reuse buffers in place during a drag, whose intermediate states never return. After a pause, keep the previous state: undo or a toggle is likely to ask for it. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-12** Histogram and colour picker should read published buffers instead of adding side effects to rendering. `author` [article: complete-pipeline-overhaul](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/complete-pipeline-overhaul/index.md)

## Lifetime

- **CACHE-13** Look up and retain an entry in one step. Retaining it afterwards leaves a gap in which another thread can free it. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-14** A flush must skip entries that somebody holds, locked or not. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **CACHE-15** Export reads the cache and adds nothing to it. In a batch of six files, peak memory fell from 9.6 to 3.0 GB with the same pixels and about the same time. `audited` `measured` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)

## Cost

- **CACHE-16** Caching is not free. For light stages on the GPU, copying the result to main memory made them slower than the CPU. Ansel decides stage by stage. `author` [article: complete-pipeline-overhaul](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/complete-pipeline-overhaul/index.md)

## What it means for Tank

- Pass each stage an immutable struct with all its inputs, and hash that struct. Reading anything else then becomes a compile-time problem (CACHE-4, CACHE-5). `inference`
- Include the algorithm version, and the backend if CPU and GPU results are not identical. `inference`
- Shared ownership in Rust removes most of CACHE-13 and CACHE-14, but not the choice of what to evict. `inference`
- Ansel needed years to reach this design. A first version can keep only the last output of each stage, if its keys already follow CACHE-7. `inference`

## Related

[history-and-concurrency](history-and-concurrency.md), [gpu-and-memory](gpu-and-memory.md)
