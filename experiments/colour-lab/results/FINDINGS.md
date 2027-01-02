# Findings of M0 on colour and tone

- Status: **provisional**. No photograph, Cobalt profile or monitor has been used yet.
- Nothing here is a decision. Recommendations are hypotheses until Paolo decides.
- Measured on 2027-01-02. Full tables: [measurements.md](measurements.md),
  [public-profiles.md](public-profiles.md).

## Summary

| Question | Starting hypothesis | Evidence so far | Still missing |
| --- | --- | --- | --- |
| Tone renderer | A | B holds hue better; typical colours differ little | Paolo's choice on photographs |
| Curve axis | Luminance Y | Against the hypothesis: L\* works at ordinary white points, Y does not | Comparison on photographs |
| Working space | Linear Rec.2020 | A tie with ACEScg | Negative values in real files |
| Adaptation without a DCP | CAT16 | Against the hypothesis: the DNG method is better in daylight and tungsten, LED is mixed | Photographs in tungsten and LED light |
| Cobalt colour and tone curve | Separable | Not in public profiles: their LookTable partly cancels the curve | The Cobalt profiles |

![Exposure sweeps from -6 to +6 EV](chart.png)

Each row is one colour, from -6 to +6 EV: grey, dark skin, light skin, foliage, blue
sky, orange, red, blue, cyan, then nearly pure Rec.709 red, green and blue.
`a-on-y` is renderer A with the luminance curve.

## Curve axis

The candidate is the generalised sigmoid of
[TONE-9](../../../docs/reference/ansel/tone-mapping.md), with independent toe and
shoulder that meet at middle grey.

- On Y, grey sits at 18% of the axis, so the curve must climb 82% above it. With white
  at +4.5 EV this takes a contrast of at least 1.46; on L\* it takes 0.74. Ordinary
  settings are therefore impossible on Y.
- A log-logistic curve does work on Y, but a single skew ties toe and shoulder together.
  With the same settings it is darker at -4 EV (L\* 3.4 against 9.2) and separates
  highlights less at +5 EV (1.1 against 3.6 L\* per EV).
- Both exponents must be above 1. Otherwise the curvature jumps at grey. This answers
  the doubt noted in the Ansel wiki about the second derivative at the pivot.

## Renderers A and B

Both use the same curve and the same soft gamut limit. Only the colour model differs.

- **Hue.** Mean drift on 190 reflectances is 1.1° for A and 0.3° for B; on skin, 0.5° and
  0.1°. ACES 2.0 has 0.5°, AgX 3.5°, and the same curve on each channel 3.7°. The judge is IPT,
  which neither renderer uses.
- **Distance.** A and B differ by a mean ΔE2000 of 0.7, 95th percentile 2.3. The choice
  matters mostly for saturated colours and bright highlights.
- **Common weakness.** Both hold saturation up to about +1 EV and then lose it quickly:
  74% and 72% at +2 EV, 31% and 32% at +3 EV. ACES 2.0 and AgX fade more gradually. In the chart
  this shows as a bright crest on orange, red and cyan before they turn pale. A softer
  gamut limit barely helps and costs midtone saturation. The highlight path needs work
  before Paolo compares the renderers on photographs.
- **White.** The curve reaches display white with a slope, which leaves a small kink
  there. An end that approaches white is an alternative to test.

## Working space

- None of the 214 reflectances has a negative component in either space.
- On the whole RGB cube of the E-M1 Mark III matrix, 24.4% of the colours are negative
  in Rec.2020 and 22.7% in ACEScg. The worst cases are identical.
- Hue errors of operations done channel by channel differ by 0.1° on average.

Rec.2020 has the D65 white of the display, so it avoids one adaptation. Nothing measured
here argues for changing the hypothesis.

## Chromatic adaptation without a DCP

Three simulated cameras photograph the ColorChecker under 14 lights. The reference is
the colour of the same patches in D65. Mean ΔE2000:

| Light | Sensor multipliers | DNG (Bradford) | CAT16 |
| --- | --- | --- | --- |
| Daylight | 0.98 to 2.78 | 0.90 to 2.50 | 0.96 to 2.49 |
| Tungsten | 3.87 to 7.45 | 2.49 to 3.48 | 3.45 to 4.00 |
| LED | 3.65 to 6.49 | 2.86 to 4.51 | 3.29 to 4.29 |

In LED light the DNG method has the lower mean on the two Bayer cameras and CAT16 on the
Foveon one. DEV-37 says to keep one method if CAT16 brings no visible advantage. These numbers point
that way, but they measure colorimetry, not appearance. No Olympus sensitivities were
available.

## LookTable and tone curve

The reader opened all 156 DCP files that Ubuntu ships with RawTherapee 5.10; 72 have
both a LookTable and a curve. Averages of the 72:

- the LookTable alone lowers median saturation by 8%;
- the curve alone raises it by 13%;
- together they raise it by 3.5%.

These tables partly undo what their curve does to colour. Using the table and ignoring
the curve, as DEV-15 says, would leave such a profile less saturated than intended.
Most of these files come from one author, so they **say nothing about Cobalt**. They
show what to look for. If Cobalt behaves the same way, DEV-15 needs a new discussion.

## Limits

- Simulated reflectances and cameras have no noise, lens flare or clipped channels.
- The camera response is synthesised from each profile's own matrices, so the profile
  test sees the tables and the curve, not the accuracy of the matrices.
- `develop` is tested on a generated DNG only. No ORF file has been decoded.
- Output was rendered for an sRGB display, not for Paolo's monitor profile.
- The DCP code has not been checked against the text of the DNG specification, which was
  out of reach. Its order of operations must be verified before it is used on Cobalt.
