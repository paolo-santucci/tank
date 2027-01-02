# White balance and camera colour

Summary: why Ansel balances white twice, which adaptation it uses, and a warning about Olympus files.

## Findings

- **WB-1** White balance has two stages. A technical D65 balance in sensor RGB prepares the data for demosaicing. Chromatic adaptation follows the input profile, in a cone-like space. They differ in mathematics and in place, so one cannot replace the other. `manual` `author` [manual: white-balance](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/white-balance.md) [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)
- **WB-2** The manual compares the adaptation spaces: `manual` [manual: color-calibration](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/color-calibration.md)

| Space | Assessment in the manual |
| --- | --- |
| CAT16 | Default |
| Linear Bradford | Accurate near daylight; consistent with ICC v4 |
| Non-linear Bradford | Sometimes better than linear, but unreliable |
| XYZ scaling | Least accurate; for tests only |

- **WB-3** A correlated colour temperature means little for a light far from daylight and black bodies. Offer a custom illuminant there. `manual` [manual: color-calibration](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/color-calibration.md)
- **WB-4** Some Olympus and Sony cameras have unexpected white-balance coefficients, which make the detected temperature invalid. The manual suspects the matrices from Adobe DNG Converter. Its workaround is to photograph a D65 screen and save a white-balance preset. `manual` [manual: color-calibration](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/color-calibration.md)
- **WB-5** Scenes with blue LEDs leave the gamut easily. Ansel offers gamut compression and optional clipping of negative values in the same module. `manual` [manual: color-calibration](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/color-calibration.md)
- **WB-6** A colour-checker profile is valid only with the adaptation, white balance and input profile used to make it. The manual evaluates it with ΔE 2000 and takes 2.3 as the just noticeable difference. `manual` [manual: color-calibration](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/color-calibration.md)
- **WB-7** Scenes often have several lights. Ansel's split-toning module blends two corrections by luminance instead of cutting a hard mask. `author` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)
- **WB-8** White also depends on local contrast, which adaptation transforms ignore. A correct transform may still need adjustment by eye. `author` [article: white-balances](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/white-balances/index.md)

## What it means for Tank

- **Check WB-4 on the reference camera.** The manual does not name models. Compare the temperature derived from the E-M1 Mark III's coefficients and matrices with a known light before showing kelvin values. `inference`
- WB-4 may affect Tank even without Ansel's code, because Tank's default matrices probably come from the same Adobe source. That origin is itself an inference in Tank's camera-colour record. `inference`
- Ansel's adaptation stage sits on a matrix input profile. A DCP has its own white-balance, matrix and table order, set by the DNG specification. Do not insert CAT16 into that sequence by analogy. Without a DCP, CAT16 is Tank's starting hypothesis, to be tested in M0 ([ADR 0002](../../adr/0002-camera-colour.md)). `inference`
- WB-5 gives test images: stage lights and blue LEDs. `inference`

## Related

[raw-input](raw-input.md), [scene-referred-pipeline](scene-referred-pipeline.md)
