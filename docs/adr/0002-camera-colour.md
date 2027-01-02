# 0002. Rawler's matrices by default, DCP profiles from the user

- Status: Accepted by Paolo, 2027-01-01; remaining points settled on 2027-01-02
- Facts checked on 2027-01-01 in dnglab (1da3b50) and LibRaw (master).

## Context

Tank needs a default camera colour for every supported camera, without depending on commercial profiles. Its own tone renderer replaces the profile's tone curve.

## Decision

1. The default camera colour comes from the matrices in Rawler's camera data.
2. The user can replace them with a DCP profile, such as a Cobalt one.
3. The tone curve of the DCP is ignored by default. The user can enable it.

The matrices are data owned by Tank's colour engine: changing the decoder must not change the colour.

## Alternatives

- **RawTherapee's bundled DCP profiles.** More detailed, and 55 of the 161 files are marked public domain or CC0, but none covers the E-M1 Mark III.
- **LibRaw or FlashRaw matrices.** Same daylight matrix for the E-M1 Mark III, but only one illuminant; Rawler has Standard Illuminant A and D65.
- **LightCraft's matrices.** Fitted to measured spectral sensitivities, but no Olympus camera is included.

## Consequences

- Rawler does not document where its matrices come from. Its repository has a script that extracts them from DNG files, and the E-M1 Mark III daylight matrix equals LibRaw's, so they probably come from Adobe DNG Converter. This is an inference.
- Rawler is LGPL-2.1-only, whose section 3 allows a copy to be distributed under a later GPL version. Keep its notices with the data.
- A matrix does not correct individual hues. Interpolate the two matrices by the colour temperature of the scene, as the DNG specification describes.
- Monochrome files have no camera colour: matrices and DCP profiles do not apply.

## Points settled on 2027-01-02

- **Cameras missing from Rawler's data.** Use the matrices stored in the file. If there are none, use approximate colour, warn the user and suggest importing a DCP.
- **LookTable.** Applied by default, with a switch to turn it off. Whether it depends on the profile's curve is still to be measured in M0.
- **Enabled profile curve.** It replaces Tank's tone mapper, whose sliders are disabled. Exposure stays available.
- **White balance.** With a DCP, follow the DNG specification. Without one, the chromatic adaptation is chosen in M0, with CAT16 as the starting hypothesis.

## Validation

Compare the default matrices with the Cobalt profiles, curve ignored and enabled, on E-M1 Mark III files and a ColorChecker when available.
