# Modules planned after the MVP

Summary: notes for denoising, sharpening, lens correction, scopes and local tone. They are outside Tank's MVP; read them when the work starts.

## Denoising

- **LATER-1** Noise variance changes with signal level. Ansel's profiled denoiser uses measurements per camera and ISO, and interpolates between ISO values. `manual` [manual: denoise-profiled](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/denoise-profiled.md)
- **LATER-2** It offers wavelets, the default, and non-local means, which costs more. It runs before the input profile so that the noise profile stays valid, and takes white-balance gains into account. `manual` [manual: denoise-profiled](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/denoise-profiled.md)
- **LATER-3** The neural RAW denoiser subtracts an estimate of the noise. It has 2 to 8 million parameters and runs offline. Its smallest model leaves a strong pattern on X-Trans; Bayer sensors behave better. `measured` [note: rawdenoiseai](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/rawdenoiseai.md)
- **LATER-4** The claim that such a network cannot invent detail is the author's argument, not a test. A wrong noise estimate can still add structure, as LATER-3 shows. `inference` [note: rawdenoiseai](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/rawdenoiseai.md)

## Lens correction

- **LATER-5** Ansel reads lensfun's calibrations but computes the correction itself, which allows GPU execution. It can also use the correction stored by the camera in the RAW file. `manual` [manual: lens-correction](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/lens-correction.md)
- **LATER-6** Lens identification depends on the metadata library: see [RAW-12](raw-input.md).

## Local contrast and tone

- **LATER-7** The tone equaliser changes exposure through a blurred luminance mask, which keeps local contrast. Its guided filter is made independent of exposure. `manual` [manual: tone-equalizer](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/tone-equalizer.md)
- **LATER-8** Filters that read neighbours change with zoom, crop and export size. `author` [article: troubleshooting-color](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/troubleshooting-color.md)

## Scopes

- **LATER-9** Scopes are computed from the reduced preview, so fine detail may be missing. `manual` [manual: scopes](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/toolboxes/scopes.md)
- **LATER-10** A warning for clipped RAW data and a warning for clipped output answer different questions. Keep both. `manual` [manual: raw-overexposed](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/toolboxes/raw-overexposed.md) [manual: clipping](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/toolboxes/clipping.md)

## Designing a control

- **LATER-11** The author's criteria: one control changes one dimension; equal steps look equal; the effect holds as dynamic range grows; excess degrades gently; gradients survive. `author` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)
- **LATER-12** A complicated parameter can often be replaced in the interface alone, without touching the pixel code or saved edits. `author` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)

## Related

[gpu-and-memory](gpu-and-memory.md), [geometry-and-tiling](geometry-and-tiling.md)
