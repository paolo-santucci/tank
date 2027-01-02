# Scene-referred pipeline

Summary: how Ansel orders its processing, which space it works in and why, and which mistakes a scene-referred engine must avoid.

## Findings

- **PIPE-1** In scene-linear data, white has no fixed value and middle grey is the anchor, at about 0.18. Every display can show middle grey, so the edit survives a change of output medium. `author` [article: scene-referred](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/scene-referred/index.md)
- **PIPE-2** Filters that imitate optics (blur, deblur, denoise, signal reconstruction) and the blending of masks belong before the display transform. After it, the brightness ratio between a highlight and its surroundings is already lost. `author` [article: scene-referred](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/scene-referred/index.md)
- **PIPE-3** The default working space is linear Rec.2020, without an upper bound. It is preferred to ProPhoto and ACES AP0 because it contains no imaginary colours. `dev-note` [note: color](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/color.md)
- **PIPE-4** CIE Lab has two limits: it does not suit high dynamic range, and its hues are not uniform between blue and purple. `dev-note` [note: color](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/color.md)
- **PIPE-5** A perceptual space is good for defining a control, and poor for mixing pixels: the mix of two complementary colours at an edge leaves a fringe. Ansel computes its newer colour controls in a perceptual space and applies the result in RGB. `author` `dev-note` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md) [note: color](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/color.md)
- **PIPE-6** That rule came from a failure. Saturation computed in dt UCS 22 darkened yellow leaves and blue sky but not the neutral line between them, which then stood out as a bright edge. The author blames the colour model, not the code. `author` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)
- **PIPE-7** Negative RGB breaks the many operations that use logarithms and powers. A pixel with zero luminance and non-zero chromaticity makes colour algorithms fail. `manual` [manual: color-calibration](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/color-calibration.md)
- **PIPE-8** Lowering the black level to add density creates negative values. It is not a contrast control. `manual` [manual: exposure](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/exposure.md)
- **PIPE-9** Exposure sets middle grey. The tone curve should not be used for that. `manual` [manual: filmic](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/filmic.md)
- **PIPE-10** Changing a module placed early in the pipeline invalidates a selection by value made in a later one: the author calls it circular editing. `author` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)

## Order of operations

The simplified order published by the author is: RAW denoising, demosaicing, RGB denoising, white balance, linear exposure, blur and deblur, linear colour changes, contrast, non-linear colour changes, compression of the dynamic range. `author` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)

It is a teaching diagram, not a specification. Ansel also applies a technical white balance before demosaicing: see [WB-1](white-balance-and-camera-colour.md).

## What it means for Tank

- Tank shares the scene-linear, floating-point design, so PIPE-1, PIPE-2, PIPE-7 and PIPE-9 apply directly. `inference`
- PIPE-3 is an argument for Rec.2020 in an open question of Tank. It is not a comparison with ACEScg, whose primaries the source does not discuss in the same terms. `inference`
- PIPE-5 and PIPE-6 are a test for renderer B, which works on JMh: check edges between complementary colours, not only flat patches. `inference`

## Related

[tone-mapping](tone-mapping.md), [white-balance-and-camera-colour](white-balance-and-camera-colour.md), [icc-and-display](icc-and-display.md)
