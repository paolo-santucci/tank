# Tone mapping

Summary: what Ansel's filmic and its AgX study show about curves, hue, chroma and gamut. This is the most useful page for renderers A and B.

The main source is a long developer report on bringing the AgX idea into filmic. Its measurements are valuable; its judgement of competing modules is the author's opinion.

## The trade-off

- **TONE-1** Applying the curve to a norm (luminance, max RGB, power norm) keeps the RGB ratios, hence the chromaticity, but flattens local contrast and can make sunsets redder than remembered. The manual names no best norm. `manual` [manual: filmic](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/filmic.md) [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-2** Applying it to each channel gives a natural path to white, but hue drifts, in opposite directions in toe and shoulder. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-3** What can be taken from AgX is the pair of matrices around a per-channel curve: one draws the primaries inwards before it, the other expands them after. Each row must sum to 1, so that grey stays grey. The first matrix must have no negative coefficient, because a logarithm follows. Both must be well conditioned. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-4** No fixed set of primary rotations corrects the hue everywhere. The worst visible drift was 32.7°, and a new fit only reached about 28.5°. The worst colours were dark cyan to azure, around −2.5 EV. `measured` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)

## Ansel's design

- **TONE-5** The report describes it as rendering in RGB, then governing in Ych: `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
  1. Clean invalid values and lift negatives, preserving luminance.
  2. Record hue and chroma in Ych.
  3. Inset matrix, log encoding, per-channel curve, outset matrix.
  4. Limit chroma to the value recorded at the input.
  5. Recover hue, weighted by chroma.
  6. Map the gamut to the working and export profiles.
- **TONE-6** The recovery control changes hue only. Chroma recovery was removed because it put a kink in highlight gradients. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-7** Across the five variants, skin hue drift goes from 10.5° (no bleach) to 1.1° (extra bleach), and chroma loss on reflective colours from 5.0% to 10.1%. Hue drift can be repaired later; lost chroma cannot. `measured` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-8** A strong outset drove the luminance of the Rec.2020 blue primary below zero, and it rendered black in a shipped version. The chroma metric did not see it, because it clamped negative values. The fit now requires positive luminance for every Rec.2020 primary and secondary. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)

## The curve

- **TONE-9** The curve is a generalised sigmoid, `u / (1 + u^p)^(1/p)`. It is monotone, has a continuous first derivative and reaches its endpoints exactly. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-10** The toe exponent is fixed at 1.5. The shoulder exponent follows the slope and the dynamic range: about 1.0 at 6.5 EV, 1.6 at 12 EV and 2.5 at 14 EV. Earlier fixed values compressed the top stop too much. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-11** Default contrast comes from matching CIECAM16 lightness between a scene at about 1000 cd/m² in average surround and a display at 100 cd/m² in dim surround, with 0.1% flare. The result is contrast 1.18 and a latitude of about 10%. Flare controls the toe. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)
- **TONE-12** Controls placed directly on toe and shoulder are easier to use than latitude plus offset. Ansel converts between the two in the interface only. `author` [article: color-controls-finally-correct](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/color-controls-finally-correct/index.md)
- **TONE-13** Explicit black and white points let the same mapper prepare a print: see [PRINT-4](print-and-proofing.md). `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)

## How to judge a renderer

- **TONE-14** The report measures hue error normalised by chroma in Yrg, and Helmholtz–Kohlrausch lightness drift with Nayatani 1997. Tolerance must be checked locally: a global average hides a visible error. `dev-note` [note: filmic-agx](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/filmic-agx.md)

## Limits of the sources

The manual is out of date here: it calls two different looks the default, and its colour-science text names version 7. The developer report says the code defaults to version 8 with medium bleach. Use the report.

## What it means for Tank

- Renderer A works on luminance, so expect TONE-1, not TONE-2. Its comparison with AgX should measure local contrast in highlights and sunsets, not only hue. `inference`
- TONE-9 is a candidate for A, with an independent exponent on each side of the pivot. Check the continuity of the second derivative at the pivot: the source claims only the first. `inference`
- Renderer B can reuse the hue and chroma metrics, but not a metric computed in the same space it renders in, which would favour it. `inference`
- Turn TONE-4 and TONE-8 into regression tests: dark cyan near −2.5 EV, and pure Rec.2020 primaries over the whole exposure range. `inference`
- TONE-11 is a method, not a constant. A print needs its own luminance, surround and flare. `inference`
- These results describe filmic. They do not show that A or B behaves in the same way. `inference`

## Related

[print-and-proofing](print-and-proofing.md), [scene-referred-pipeline](scene-referred-pipeline.md)
