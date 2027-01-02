# ICC profiles and display

Summary: what Ansel learned about using LittleCMS at interactive speed, and the state of display colour on Linux.

## LittleCMS

- **ICC-1** LittleCMS has no call that duplicates a profile. Saving a display profile and opening it again took 1.02 ms; building a transform took 2.2 to 38 ms. `audited` `measured` [note: colorprofiles](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/colorprofiles.md)
- **ICC-2** Preparing the output conversion took about 76 ms at each update. Keeping the transform while its inputs were unchanged lowered the average to 3.8 ms. `audited` `measured` [note: colorprofiles](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/colorprofiles.md)
- **ICC-3** A transform does not keep its source profiles alive for the caller. Record who owns each handle. A profile embedded in an image belongs to that image; the shared list is filled only at start-up. `audited` [note: colorprofiles](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/colorprofiles.md)
- **ICC-4** Copy all display and proof settings at once, then use that same copy for the cache key and for rendering. `audited` [note: colorprofiles](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/colorprofiles.md)
- **ICC-5** To detect a colour regression, compare decoded pixels. File hashes change with the metadata. The typical error is a shift of one code value. `audited` [note: colorprofiles](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/colorprofiles.md)
- **ICC-6** Ansel applies matrix profiles with its own code and uses LittleCMS for LUT profiles. The manual calls its own path about ten times faster. `manual` [manual: rendering-method](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/color-management/rendering-method.md)
- **ICC-7** A LUT profile does not give filmic a gamut to map to: gamut mapping falls back to the working space. Most vendor print profiles are LUT profiles, so this matters for print. `manual` [manual: filmic](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/darkroom/modules/filmic.md)

## Rendering intents

- **ICC-8** If a profile lacks the tables of an intent, the result silently falls back to another one. Changing intent may therefore change nothing. `author` [article: printing](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/workflows/printing/index.md)
- **ICC-9** The author's troubleshooting page says colorimetric intents do not work at all, without analysing why. ICC-8 is a more likely explanation. Do not repeat the claim as a fact about LittleCMS. `author` [article: troubleshooting-color](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/troubleshooting-color.md)

## Display on Linux

- **ICC-10** Calibration (white point and response, loaded in the video card) and profiling (the matrix or LUT applied to the image) are two stages. An application applies only the second and depends on the first. `author` [article: color-management-linux](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/color-management-linux.md)
- **ICC-11** In June 2026 the author advised against photo editing on Wayland: under it Ansel could not obtain the monitor profile, and the user had to choose it by hand and change it when the window moved. `author` [article: color-management-linux](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/color-management-linux.md)
- **ICC-12** If the compositor starts managing colour, an application that has already converted its image must be able to say so, or the conversion happens twice. The article says GTK 3 cannot. `author` [article: color-management-linux](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/color-management-linux.md)
- **ICC-13** For monitors, the author prefers a matrix with one curve to LUT profiles, and wants an average ΔE 2000 below 2. `author` [article: troubleshooting-color](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/troubleshooting-color.md)
- **ICC-14** A change of monitor profile must refresh the developed image. Thumbnails need their own colour tag: see [THUMB-1](thumbnails.md). `audited` [note: colorprofiles](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/colorprofiles.md)

## What it means for Tank

- Store the transform with a key made of profile contents, intent, flags and pixel formats (ICC-2, ICC-4). `inference`
- Give the profile and the transform separate Rust owners, and check the lifetime rules of the chosen binding (ICC-3). `inference`
- When an intent is missing from a profile, tell the user (ICC-8). `inference`
- ICC-11 and ICC-12 describe GTK 3 and a moment in time. Check the current Wayland protocol and GTK 4 before drawing any conclusion for Tank. `inference`

## Related

[print-and-proofing](print-and-proofing.md), [thumbnails](thumbnails.md)
