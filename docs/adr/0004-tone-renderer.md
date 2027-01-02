# 0004. Perceptual renderer (B) as the tone mapper

- Status: Proposed. Paolo chose renderer B over A on 2027-01-02; the terms below await his approval.
- Evidence: [colour laboratory findings](../../experiments/colour-lab/results/FINDINGS.md), and renderings of ten private ORF files and one public sunset.

## Context

The specification leaves the choice between renderer A (asymmetric sigmoid on luminance) and B (perceptual, JMh) to Paolo, on images. Only the winner enters the MVP. Both use the same tone curve, so the choice concerns colour: what happens to hue and saturation while the curve compresses the light.

"B" is a provisional name.

## Decision

1. Tank's tone mapper is renderer B. It applies the curve to CAM16 J, keeps the saturation of the scene, and reduces only colourfulness when the display cannot show a colour.
2. The curve is the pivot sigmoid of the laboratory, drawn on L\*, with independent toe and shoulder. Starting values: toe exponent 3 and landing at white 50%, both chosen by Paolo on photographs.
3. The hue of bright colours can move towards the hue that the same curve gives on each RGB channel. The user can set the amount on each photograph. Proposed starting value: 50%.
4. Two values used in the comparison are proposed as starting points and not yet judged on their own: saturation +25%, and chroma that follows half of the highlight compression ("colour in highlights" in DEV-8).

Renderer A stays in the laboratory as a reference and does not enter the application.

## Alternatives

- **Renderer A.** Simpler and faster. On simulated reflectances its mean hue drift is 1.1°, against 0.3° for B. On ordinary colours the two look almost alike (mean ΔE2000 0.7), but at a sunset A fades orange more.
- **Filmic v8 of Ansel (AgX).** Richer colour next to the sun. Its hue control changes the whole image: the setting that makes the sunset golden turns blue skies violet and a red garment orange. It is GPL-3.0-or-later, so it could be ported.
- **AgX of three.js and ACES 2.0.** Kept as references. They have no control over hue drift.

## Consequences

- B costs about 9 times as much as A and 16 times as much as filmic v8: 5.3, 0.6 and 0.34 µs per pixel in the laboratory, on one thread of a 2.3 GHz Xeon, in `f64` and without optimization. About three quarters of it is the search for the display gamut limit. Without that search B takes about 1.3 µs, so the application should replace it with a table or a closed form.
- Keeping the hue turns a bright orange into salmon pink. The hue shift exists for this, and it is one more control: DEV-8 does not list it, so the specification needs a change.
- A full landing at white needs a white point above about +3.8 EV at the starting contrast of 1.2. Below that Tank must reduce it, as the laboratory does.
- The 99.5 percentile white of DEV-26 cuts off the sun when it covers little of the frame. That rule needs its own decision.
- The yellow-green ring around a clipped sun does not come from the renderer. It should be checked again once DEV-27 exists.
- B targets the display (DEV-21). Nothing here covers paper.

## Validation

- Monotonic curve, neutral greys, defined output for NaN, infinity, zero and negative input: tested in the laboratory and to be kept in the application.
- Paolo repeats the judgement on his calibrated monitor with full-resolution images once demosaicing exists (M1).
- The GPU version matches the CPU reference within a documented tolerance.
