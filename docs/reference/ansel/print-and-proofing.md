# Print and soft proofing

Summary: figures on the tonal range of paper, black point compensation through the tone mapper, and the limits of soft proofing.

## The range of paper

- **PRINT-1** Paper white matches the top of the file; the deepest ink does not match its bottom. Everything darker than the paper's black prints as one solid tone unless it is remapped. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **PRINT-2** Figures given by the sources: `author` `manual` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md) [manual: clipping](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/toolboxes/clipping.md)

| Medium | Contrast | Dmax | Range |
| --- | --- | --- | --- |
| Matte print (article) | 50:1 | 1.7 | 5.6 EV |
| Fine-art matte (manual) | – | – | 5.3 EV |
| Glossy print (article) | 200:1 | 2.3 | 7.6 EV |
| Colour glossy (manual) | – | – | 8.0 EV |
| Black-and-white glossy (manual) | – | – | 9.0 EV |
| ICC reference black point | 287:1 | 2.5 | 8.2 EV |
| sRGB, 8 bits, encoded | 6588:1 | 3.8 | 12.7 EV |

They are orders of magnitude. Another page by the same author gives about 100:1 for glossy paper. [article: troubleshooting-color](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/troubleshooting-color.md)

## Black point

- **PRINT-3** Black point compensation as an offset can shift hues. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **PRINT-4** Ansel raises the target black of its tone mapper instead. Middle grey and white stay in place, and hue and saturation stay under the mapper's control. The file is then exported with relative colorimetric intent. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **PRINT-5** Without a printer profile, the target black can be estimated by printing a chart of near-black patches and noting the darkest one that differs from solid black. The reading is an empirical setting, not a measure of contrast. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **PRINT-6** Some processes, such as instant film printers, need the same correction at the white end. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)

## Profiles and proofing

- **PRINT-7** A printer profile holds for one combination of driver, paper and ink. `author` [article: troubleshooting-color](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/troubleshooting-color.md)
- **PRINT-8** Perceptual tables are made for a given source space, often sRGB or Adobe RGB. Coming from a wide space then needs two gamut mappings, each with its own shifts. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **PRINT-9** A correct soft proof shows greyish blacks, because it reproduces the lower contrast of paper. Users report it as a fault. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **PRINT-10** The author considers soft proofing of little use beyond checking that gradients stay smooth, and thinks gamut warnings cause needless worry. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **PRINT-11** To judge an image, match screen white to a sheet of paper under the room light and use a mid-grey surround. The manual's assessment mode adds a thin white border and a thick grey one, following ISO 12646:2008. `manual` `author` [manual: color-assessment](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/toolboxes/color-assessment.md) [article: troubleshooting-color](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/troubleshooting-color.md)
- **PRINT-12** Clipping of luminance and clipping of gamut have different causes. Ansel's warning can show them separately. `manual` [manual: clipping](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/toolboxes/clipping.md)

## What it means for Tank

- Ansel prepares the print inside the tone mapper (PRINT-4). Tank decided otherwise: the tone mapper targets the calibrated display, and paper belongs to a later soft-proofing module. PRINT-4 remains useful for the method that module could use: a remapping that keeps middle grey and hue, instead of an offset. `inference`
- The target can come from a measured paper black, from the profile's black point or from PRINT-5. They may disagree, so record which one was used. `inference`
- Do not apply PRINT-4 and ICC black point compensation together without testing: both lift the blacks. `inference`
- PRINT-10 is one person's experience. Tank treats fine-art print as a central requirement, so test proofing with real papers instead of adopting the opinion. `inference`

## Related

[tone-mapping](tone-mapping.md), [icc-and-display](icc-and-display.md)
