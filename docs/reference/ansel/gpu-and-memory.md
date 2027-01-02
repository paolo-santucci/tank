# GPU accuracy and memory

Summary: numerical traps of GPU drivers, and how Ansel keeps its memory within what the system can give.

Ansel uses OpenCL. Nothing here was measured on Vulkan.

## Numerical accuracy

- **GPU-1** Fast and unsafe math flags let a driver replace standard functions. On an Intel P630, `erf` returned 0 for arguments below about 0.001 and `pow` was up to 41% wrong. `measured` [note: opencl-math-accuracy](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/opencl-math-accuracy.md)
- **GPU-2** Removing those flags cost nothing measurable: 0.4% over a whole pipeline, within the noise. `measured` [note: rawdenoiseai](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/rawdenoiseai.md)
- **GPU-3** Compensated sums break when the compiler may reorder operations. `dev-note` [note: opencl-math-accuracy](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/opencl-math-accuracy.md)
- **GPU-4** A platform can announce a feature it lacks. Apple's OpenCL defines the macro for double precision on hardware without it, so test the device, not the macro. `audited` `measured` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **GPU-5** Ansel ships a standalone program that scores each device against a double-precision reference. `dev-note` [note: opencl-math-accuracy](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/opencl-math-accuracy.md)
- **GPU-6** With safe math, the neural denoiser agreed between CPU, GPU and its training reference within 2 × 10⁻⁷. `measured` [note: rawdenoiseai](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/rawdenoiseai.md)

## Memory use

- **GPU-7** A stage can use far more memory than it declares. Highlight reconstruction used about 2.8 times its estimate, and one failed allocation disabled the GPU for the session. `audited` `measured` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **GPU-8** Recycled memory is not zeroed. A stage that reads what it did not write gives results that depend on earlier work. To find it, fill new buffers with a huge but finite number. NaN hides the fault, because comparisons and `fmax` discard it. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **GPU-9** Write every channel, alpha included, on both backends. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **GPU-10** A failed allocation must stop the pipeline with a message that names the image, the stage and the size. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)

## Pressure from the system

- **GPU-11** A memory budget set at start-up is only a plan. Limit it by physical memory and by the control group, which applies inside Flatpak. `audited` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **GPU-12** Free memory is not enough as a signal. On a machine with 24 GB and full swap, systemd-oomd killed Ansel while memory still seemed available. Ansel now also follows the kernel's pressure counters (PSI). `audited` `measured` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)
- **GPU-13** After pressure falls, raise the limit slowly. Restoring it in about 80 seconds brought the stall back five times in five minutes. `audited` `measured` [note: pipeline-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-cache.md)

## Loading modules

- **GPU-14** Linking 90 processing modules statically saved about 136 ms at start-up and removed a class of binary mismatches. It did not make pixels faster. `measured` [note: static-iop](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/static-iop.md)

## What it means for Tank

- GPU-1 supports the decision to validate on the CPU first. For Vulkan, check the precision the specification requires for each SPIR-V function, and test each driver. `inference`
- Use the same tolerance test for shaders and the CPU reference, with inputs near zero (GPU-1, GPU-6). `inference`
- Safe Rust prevents GPU-8 on the CPU, not in GPU buffers. `inference`
- Tank's modules can be disabled at run time and still be linked statically (GPU-14). `inference`

## Related

[geometry-and-tiling](geometry-and-tiling.md), [pipeline-cache](pipeline-cache.md)
