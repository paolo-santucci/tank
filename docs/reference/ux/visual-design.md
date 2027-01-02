# Visual design

Summary: how to make Tank beautiful without letting the interface disturb the photograph. The visual language itself is still to be defined and is approved by Paolo.

## Theme and colour

- **VIS-1. A dark style is a legitimate default.** The HIG recommends it mainly for apps that display rich visual content. Follow the user's choice if they prefer light. `hig` [hig-ui-styling](sources.md#hig-ui-styling)
- **VIS-2. Dark interface and image surround are separate decisions.** A dark surround changes the perceived image; see [colour-viewing-and-proofing](colour-viewing-and-proofing.md). `study` [daniels-1997](sources.md#daniels-1997)
- **VIS-3. Surfaces near the photograph have no hue.** Coloured surrounds shift the perceived neutral point towards their own hue, more so with stronger chroma. `study` [rosen-2008](sources.md#rosen-2008)
- **VIS-4. Use the accent colour sparingly in Develop,** for small state marks and never on large areas near the image. The system accent is a user preference, so departing from it needs a reason; see [convention-conflicts](convention-conflicts.md). `inference`
- **VIS-5. Reserve saturated colour for meaning:** destructive action, error, clipping. Always add a second cue. `standard` [wcag-use-of-color](sources.md#wcag-use-of-color)
- **VIS-6. Use theme variables, not fixed colours,** so that light, dark and high contrast all work. The photograph's surround is the exception: its value is controlled and documented. `hig` `inference` [hig-ui-styling](sources.md#hig-ui-styling)

## Hierarchy and density

- **VIS-7. One focal point per view:** the photograph or the grid. Headings, controls and metadata step back through size, weight and contrast before boxes and lines. `hig` `inference` [hig-typography](sources.md#hig-typography)
- **VIS-8. Prefer space and alignment to borders.** `inference`
- **VIS-9. Dense but not cramped.** Adjustment panels are for frequent expert use, so they can be more compact than a settings page, within the target sizes in [accessibility](accessibility.md). Newcomers criticise very small, detailed controls in existing software. `convention` `inference` [pixls-darktable-ui](sources.md#pixls-darktable-ui)
- **VIS-10. Use one spacing scale and a shared grid.** Labels, tracks and numbers line up across modules. `inference`
- **VIS-11. Remove before decorating.** Every extra element competes with the needed ones. `guide` [nng-heuristics](sources.md#nng-heuristics)

## Typography and icons

- **VIS-12. Use the system font, few sizes and few weights.** No all-caps labels, no italics for emphasis, no fixed pixel sizes. `hig` [hig-typography](sources.md#hig-typography)
- **VIS-13. Numbers that change use tabular figures** so they do not jump. `inference`
- **VIS-14. Use real typographic characters:** × for dimensions, an en dash for ranges, a narrow no-break space before units. `hig` [hig-typography](sources.md#hig-typography)
- **VIS-15. Icons only when photographers recognise them;** otherwise text. Few icons are truly universal, though specialists know those of their field. Use one monochrome symbolic family. `hig` [hig-ui-icons](sources.md#hig-ui-icons)
- **VIS-16. Do not put text on the photograph.** If a label must overlap it, give the label its own background. `hig` `inference` [hig-typography](sources.md#hig-typography)

## Motion

- **VIS-17. Motion explains a change of place or state, then ends.** Nothing moves for decoration beside an image being judged. `inference`
- **VIS-18. Image adjustments are not animated.** An eased transition between two renderings hides the difference the user is trying to see. `inference`
- **VIS-19. Respect the reduced-motion setting.** `standard` [wcag-animation](sources.md#wcag-animation)

## Finish

Beauty here is the sum of verifiable details: aligned baselines, consistent radii, no layout shift, no flash between photographs, sharp icons on scaled displays, good empty states, and correct light, dark and high-contrast styles. Show Paolo real screens with real photographs, in variants when the choice is open; an agent does not approve aesthetics.
