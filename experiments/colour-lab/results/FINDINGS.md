# Findings of M0 on colour and tone

- Status: **provisional**. Ten ORF photographs of Paolo's and one CR2 from the
  pixls.us forum have been used; none is in this repository.
  Nothing has been judged on the calibrated monitor yet (TEST-2).
- Nothing here is a decision. Recommendations are hypotheses until Paolo decides.
- Measured on 2027-01-02. Full tables: [measurements.md](measurements.md),
  [public-profiles.md](public-profiles.md).

## Summary

| Question | Starting hypothesis | Evidence so far | Still missing |
| --- | --- | --- | --- |
| Tone renderer | A | B holds hue better; typical colours differ little. Holding hue turns a sunset pink, and B recovers more colour there | Paolo's choice on his monitor |
| Curve axis | Luminance Y | Against the hypothesis: L\* works at ordinary white points, the same sigmoid on Y does not | Paolo's choice on his monitor |
| Working space | Linear Rec.2020 | A tie with ACEScg, on photographs too | Nothing known |
| Adaptation without a DCP | CAT16 | Against the hypothesis: the DNG method is better in daylight and tungsten, LED is mixed. On photographs the two are hard to tell apart | A colour chart in tungsten and LED light |
| Cobalt colour and tone curve | Separable | Not in public profiles: their LookTable partly cancels the curve. Cobalt was measured privately | Paolo's decision on what to publish |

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
- **Cost.** B takes 5.3 µs per pixel, A 0.6 and filmic v8 0.34, with every control on, in
  release mode on one thread of a 2.3 GHz Xeon (200,000 random colours, five runs within 2%).
  About three quarters of the time of B is the bisection for the gamut limit: without it B
  takes 1.3 µs.
- **Common weakness.** Both hold saturation up to about +1 EV and then lose it quickly:
  74% and 72% at +2 EV, 31% and 32% at +3 EV. ACES 2.0 and AgX fade more gradually. In the chart
  this shows as a bright crest on orange, red and cyan before they turn pale. A softer
  gamut limit barely helps and costs midtone saturation. `--fade` makes chroma follow the
  compression of the curve instead: at 0.5 near-white surfaces lose their colour cast, at the
  price of some saturation at 0 EV. It hardly changes the measured roughness.
- **White.** The curve reaches display white with a slope, which leaves a kink and draws an
  edge around the sun. With white at +4.7 EV it still gains 4.7 L\* per EV at +4.5 EV, and filmic
  v8 2.4. `--landing` removes the slope at white: at 1 the sun melts into the sky as in filmic
  v8, at 0.5 the disc remains with a softer edge. It needs room: at contrast 1.2, a white below
  about +3.8 EV allows only a part of it, and the program says so.
  Paolo chose 0.5 on the sunset.
- **Black.** With black at -5 EV and the toe exponent of 1.5, grey at -3 EV has L\* 11.1, against
  6.1 in filmic v8. Paolo finds these shadows too open. `--toe` 2.5 gives 8.1 and 3 gives 7.1, and
  the value at -1 EV falls by about 1 only. The contrast at middle grey does not change. Paolo
  chose 3. `develop` uses these two choices; the measurements in this file do not.

- **Saturation.** A and B keep the saturation of the scene, while a curve applied to RGB
  channels raises it with contrast. Replacing such a curve with A or B makes colours duller
  at equal brightness. `--saturation` gives it back as a separate control.
- **A sunset with the sun in frame** ([CR2 from the pixls.us forum](https://discuss.pixls.us/t/playraw-sunset-on-ferry/4646);
  its metadata say "Creative Commons license" without naming one) shows that low hue drift is not
  always the better result. A and B keep the hue of bright orange, which then pales into
  salmon pink; a curve on each channel turns it golden. `--hue-shift` moves A and B towards
  that hue. At 0.5 and 1 the pink is reduced or gone; B keeps more colour than A.
- **Filmic v8 of Ansel**, its AgX, is a closer reference than the AgX of three.js. The port
  agrees with the C code within 1e-4 on 99.8% of 72,000 colours; the rest are almost black
  colours with negative channels, off by 0.002 at most. Its "color preservation" chooses
  the hue: -100% keeps the whole drift of the per-channel curve, 100% none. On the sunset
  -100% gives the golden sky and keeps more colour next to the sun than B, but merges the
  disc with the sky. The same setting turns blue skies violet and a red garment orange on
  other photographs. So the amount of drift depends on the
  photograph, and one fixed value cannot suit all. `--hue-shift` is the same kind of
  control for A and B.
- **Three exports from Ansel itself** of that file look like the port with the same
  settings, apart from a scene exposure 0.25 EV higher and about 25% more chroma. Since the
  tone mapper is verified, the cause lies before it, and is not identified. Ansel
  shows no yellow-green ring.
- **White point.** On that file the 99.5 percentile of DEV-26 puts white at +4.1 EV and
  the brightest pixel is at +4.6 EV, so the sun merges with the sky around it. White at +4.7 EV
  keeps the disc, but shows a yellow-green ring where a channel has clipped. AgX and
  ACES 2.0 show it too: it comes from the missing highlight reconstruction (DEV-27).
- **Brightness.** Each renderer places middle grey differently. `--match` exposes every
  one to the mean L\* of A, or the brighter image wins for the wrong reason.

## Working space

- None of the 214 reflectances has a negative component in either space.
- On the whole RGB cube of the E-M1 Mark III matrix, 24.4% of the colours are negative
  in Rec.2020 and 22.7% in ACEScg. The worst cases are identical.
- Above -6 EV, nine of the ten photographs have at most 0.34% of their pixels negative in
  Rec.2020 and 0.24% in ACEScg. An interior with coloured LED light has 7.4% and 6.4%.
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

On the ten photographs, between 3160 and 5400 K, the two methods differ by a median ΔE2000 of
0.1 to 0.3, and of 0.8 (1.8 at the 95th percentile) in the warmest one. This shows distance,
not which one is right.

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

## Reading DCP files

The code follows the text of DNG 1.7.1.0, with two departures: LookTable values above 1 are
not clipped, and no automatic black subtraction is applied. A profile without a
`ProfileToneCurve` is not a linear profile: Adobe software then uses its own default curve.
DEV-15 does not say what enabling the curve does in that case.

## Limits

- Simulated reflectances and cameras have no noise, lens flare or clipped channels.
- The camera response is synthesised from each profile's own matrices, so the profile
  test sees the tables and the curve, not the accuracy of the matrices.
- Photographs are reduced and have no demosaicing, highlight reconstruction or sharpening.
  FlashRaw decoded all ten; its output was not compared with Rawler's.
- Automatic exposure is a simplified DEV-25.
- The Adobe default curve is a spline through 14 of its 1025 published points.
- Output was rendered for an sRGB display, not for Paolo's monitor profile.
