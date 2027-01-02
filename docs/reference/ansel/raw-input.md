# RAW input

Summary: how Ansel classifies files, reads levels and builds camera colour from DNG metadata, with the decoder traps it found.

## Kinds of image

- **RAW-1** The class given by the file extension is provisional. Ansel resolves it after the first decode, into mosaic RAW, linear RAW, low-range RGB, high-range RGB or unknown. `dev-note` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)
- **RAW-2** "Needs black and white levels" and "needs demosaicing" are two separate questions. Linear DNG, sRAW and monochrome sensors answer them differently. `dev-note` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)
- **RAW-3** A floating-point buffer does not prove that an image has a high dynamic range. `dev-note` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)
- **RAW-4** A stage should declare the format of its own input and not reuse the description of the stage before it. `dev-note` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)

## Levels

- **RAW-5** For linear DNG files with several samples per pixel, rawspeed leaves the black level at 0. The result is a magenta veil, so Ansel reads the `BlackLevel` tag itself. `dev-note` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)
- **RAW-6** The declared white point can be wrong in both directions. See [HL-4](demosaic-and-highlights.md) for a way to measure it. `audited` [note: highlights-reconstruction](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/highlights-reconstruction.md)
- **RAW-7** The second green white-balance coefficient can be NaN or 0. Copy the first green, except on sensors with four real colours. `dev-note` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)

## DNG colour matrices

- **RAW-8** `ColorMatrix` is not adapted to its calibration illuminant. Ansel builds the D65 matrix by interpolating the calibrations in inverse temperature, with no Bradford step. The note says the DNG SDK does the same. One X-Pro2 file carries matrices for both illuminant A and D65: when the D65 matrix was predicted from the A matrix, the largest error was 0.218 unchanged, and 0.479 to 1.171 with each adaptation tried. `measured` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)
- **RAW-9** Ansel does not apply `AnalogBalance` or `CameraCalibration`. On the files examined the effect was 2–5%. This is a known gap, not a recommendation. `dev-note` [note: image-type-detection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-type-detection.md)

## Decoders and metadata

- **RAW-10** Ansel records which decoder to use for the whole application, not for each image, and the manual warns that the same edit may look different after a change of decoder. `manual` [manual: processing](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/processing.md)
- **RAW-11** The manual lists Olympus ORF among the files that seem to work through LibRaw, and advises against LibRaw where rawspeed works. `manual` [manual: processing](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/processing.md)
- **RAW-12** Upgrading the metadata library can change lens names. With Exiv2 0.28.8, 394 lenses were no longer identified in a library of 2165 Canon shots. Ansel bundles version 0.27.7. `measured` [note: exiv2](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/exiv2.md)
- **RAW-13** Exiv2 needs its ISOBMFF option to read CR3 files. `dev-note` [note: exiv2](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/exiv2.md)

## What it means for Tank

- RAW-1 to RAW-4 fit Tank's plan to accept mosaic, linear RGB, three-layer and single-channel data. Model the layout and the levels as separate types. `inference`
- RAW-8 is a test case for the DNG path: compare with the DNG SDK before trusting either. One file is weak evidence. `inference`
- RAW-10 suggests storing the decoder and its version with each edit. `inference`
- RAW-5 and RAW-7 deserve fixtures whatever decoder is used. None of these findings was tested on FlashRaw or Rawler. `inference`

## Related

[demosaic-and-highlights](demosaic-and-highlights.md), [white-balance-and-camera-colour](white-balance-and-camera-colour.md)
