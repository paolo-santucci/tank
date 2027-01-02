# Accessibility

Summary: measurable minimums. WCAG 2.2 is a web standard; Tank uses levels A and AA as its target (`inference`), together with the HIG's tests. These targets hold whichever toolkit is chosen, including those whose only source here is the HIG.

| ID | Requirement | Source |
| --- | --- | --- |
| **ACC-1** | Text contrast of at least 4.5:1, or 3:1 for large text | `standard` [wcag-contrast](sources.md#wcag-contrast) |
| **ACC-2** | Contrast of at least 3:1 for what identifies controls and their state, including slider thumb and focus | `standard` [wcag-non-text](sources.md#wcag-non-text) |
| **ACC-3** | Colour is never the only sign of a state or warning | `standard` [wcag-use-of-color](sources.md#wcag-use-of-color) |
| **ACC-4** | Targets of at least 24×24 logical pixels, or enough spacing | `standard` [wcag-22-new](sources.md#wcag-22-new) |
| **ACC-5** | Every drag has an alternative without dragging; keyboard access is a separate requirement | `standard` [wcag-dragging](sources.md#wcag-dragging) |
| **ACC-6** | The focused element is visible and not entirely covered | `standard` [wcag-22-new](sources.md#wcag-22-new) |
| **ACC-7** | Single-character shortcuts can be turned off or remapped, or work only on focus | `standard` [wcag-character-keys](sources.md#wcag-character-keys) |
| **ACC-8** | Every control has an accessible name; a slider also exposes value, unit and range | `hig` `inference` [hig-accessibility](sources.md#hig-accessibility) |
| **ACC-9** | Text follows the system size; panels do not clip when it is enlarged | `hig` [hig-accessibility](sources.md#hig-accessibility), [hig-typography](sources.md#hig-typography) |
| **ACC-10** | High contrast works, with the photograph itself unchanged | `hig` `inference` [hig-accessibility](sources.md#hig-accessibility) |
| **ACC-11** | Non-essential motion stops when the user asks for less motion; nothing flashes | `standard` `hig` [wcag-animation](sources.md#wcag-animation), [hig-ui-styling](sources.md#hig-ui-styling) |

ACC-11's motion criterion is level AAA in WCAG; it is included because GTK and libadwaita already support the setting. [gtk-source](sources.md#gtk-source), [libadwaita-source](sources.md#libadwaita-source)

## Points specific to a photo application

- **ACC-12. Custom-drawn widgets are the main risk.** Canvas, grid, curves and histograms have no free accessibility: plan roles, names, values and keyboard behaviour when designing them. `inference`
- **ACC-13. Curves and 2D controls have an equivalent list of numbers.** `inference`
- **ACC-14. A photograph's accessible name** uses what is known, such as file name, date and status. Do not invent a description. `inference`
- **ACC-15. Clipping overlays must work for colour-blind users.** → COL-13. `standard` [wcag-use-of-color](sources.md#wcag-use-of-color)
- **ACC-16. Quiet does not mean illegible.** Dimmed labels beside the photograph must still satisfy ACC-1. `standard` [wcag-contrast](sources.md#wcag-contrast)

## Test with

Keyboard only; screen reader; large text; high contrast; reduced motion; on-screen keyboard; 1024×600 window. The first four and the on-screen keyboard are the HIG's own list. `hig` [hig-accessibility](sources.md#hig-accessibility) An automatic check does not replace them.
