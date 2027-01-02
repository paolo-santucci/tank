# Design system

> **Status:** Proposed, except the greys and accent, which Paolo decided on 2027-01-02.
> **Last updated:** 2027-01-02

The look and behaviour shared by every Tank screen. Paolo asked for it to rest on UX principles and to take Capture One as its style reference. Rules are cited by ID from the [UX wiki](reference/ux/index.md). The values below run in a [trial of the Develop screen](../experiments/design-system/README.md).

The toolkit is still open. The trial uses craft-ui because it was the densest of the three; the principles, colours and component rules hold with any toolkit, the exact sizes may not.

## Decided

Paolo chose proposal A on 2027-01-02, and UI-2 in the [specification](specs/mvp.md) follows it.

| | Panels | Around the photograph | Accent |
| --- | --- | --- | --- |
| **A, chosen** | Dark `#2E2E2E` | Mid-grey `#777777` | Orange |
| B | Dark `#2E2E2E` | Dark `#3C3C3C` | Orange |
| C, the earlier UI-2 | `#686868` | `#777777` | White |

A has the dark panels of Capture One and keeps the mid-grey surround for judging tones: a photograph looks lighter on a dark surround, which matters for work meant for print. The surround can still be switched in one action (COL-2). On C's grey, orange has too little contrast for a control (about 2.3:1 against the 3:1 of ACC-2), hence its white accent.

The [toolkit](../experiments/toolkit/README.md) is still open.

## Principles

1. **The photograph is the only colourful and the only large thing** (PRI-1, VIS-7). Surfaces have no hue (VIS-3, COL-1).
2. **Colour means "changed" or "on".** An untouched panel has almost no accent; what was edited is visible at a glance (VIS-4, CTL-6).
3. **Dense, never cramped.** One adjustment takes one line, and every target is at least 24×24 (VIS-9, ACC).
4. **One grid.** Names, tracks and numbers line up across all modules (VIS-10).
5. **Nothing moves** when a value changes (CTL-20, VIS-13).
6. **Every gesture has a visible equivalent** (INP-10) and a keyboard one (UI-7).

## What comes from Capture One

| Capture One | Tank |
| --- | --- |
| Neutral viewer whose background can change ([support](https://support.captureone.com/hc/en-us/articles/360002484197)) | Kept: dark, mid-grey and white |
| Orange marks active states | Kept, and restricted to changed values, switches that are on and focus |
| Collapsible tools with reset at the right of the header ([support](https://support.captureone.com/hc/en-us/articles/360009649218)) | Kept; the reset is enabled only when something changed (CTL-16) |
| Name, slider and number on one line | Kept. From memory, not confirmed in its documentation |
| Double-click resets a slider | Kept, next to the visible reset (CTL-6) |
| The wheel over a slider changes it | **Not kept:** it scrolls the panel, unless the slider has focus (CTL-8) |
| Icons for most tools | **Not kept:** text, unless photographers recognise the icon (VIS-15) |

No icon, asset or measured colour of Capture One is used. The greys are our own.

## Colours

Ratios are computed by [`check-contrast.py`](../experiments/design-system/check-contrast.py) against the surface each colour sits on. Like UI-2, all greys are meant to go through the monitor profile.

| Role | Value | Contrast |
| --- | --- | --- |
| Bars | `#242424` | |
| Panels | `#2E2E2E` | |
| Fields | `#1F1F1F` | |
| Selected item | `#4A4A4A` | |
| Dividers | `#1E1E1E` | Decorative |
| Surround: dark, mid, white | `#3C3C3C`, `#777777`, `#FFFFFF` | |
| Text | `#E0E0E0` | 10.3:1 |
| Secondary text, control names | `#B8B8B8` | 6.9:1 |
| Edge of fields and switches | `#8A8A8A` | 3.9:1 |
| Slider groove | `#7C7C7C` | 3.3:1 |
| Accent | `#F08A2C` | 5.4:1 |
| Focus ring | `#F59A45` | 6.2:1 |

Green, yellow, red and blue are kept for messages and always come with words (ACC-3).

## Type and space

- The system font, two weights: regular, and semibold for module titles only (VIS-12). The trial uses the font bundled with the toolkit.
- Numbers use the same font with tabular figures, right-aligned, with their unit (CTL-2, VIS-13).
- Sizes are logical points and follow the scale of the desktop.

| Measure | Points |
| --- | --- |
| Adjustment panel, and its inner margin | 340, 12 |
| Distance between two adjustment lines | 26 |
| Number | 60, enough for `25000 K` |
| Slider track | About 150 |

The column of names is as wide as its longest name, so names stay short: "Colore alte luci" instead of "Colore nelle alte luci" alone gave the sliders some 30 points, after Paolo asked for longer ones.

From the white balance title to the tone title this takes 275 points, against 373 in the first craft-ui screen, 580 in libcosmic and 598 in libadwaita. The whole panel fits a 1024×600 window without scrolling (WRK-10).

## Components

| Component | At rest | In use | Keyboard and screen reader |
| --- | --- | --- | --- |
| **Adjustment** | Grey track, number without a box | Orange from the default to the handle once changed, with a tick on the default. The number shows a field on focus | Tab reaches slider and number; arrows step; the name is read with each |
| **Module header** | Arrow, title, dimmed reset | The reset lights up when a value differs from the default | Both are buttons with a name |
| **Switch** | Outline | Orange fill and handle on the right, so colour is not the only sign (ACC-3) | Space |
| **Menu field** | Dark field with an edge | List under the field | Arrows, Enter, Esc |
| **Segmented choice** (Library/Develop, Fit/100%, surround) | Grey text | Lighter box around the current one; no orange | Arrows |
| **Command in a bar** | Text without a box | Box when on | Enter or Space |
| **Unavailable control** | Dimmed, in its place | Gives the reason (CTL-19) | Reason is readable |

Modules follow one order in the header: arrow, title, on/off when the module has one, reset (CTL-16). Rarely used adjustments go in a collapsed section that must say when it holds a changed value (CTL-18); the trial does not show this yet.

## Open questions

- **Precision of the sliders.** With the name on the same line the track is about 150 points, where the 2000–25000 K range moves some 150 K per point. Typing, arrows and fine steps (CTL-5) help. Alternatives: a non-linear temperature scale, a wider panel, or the name above the track, which costs height.
- **Dividers or space.** VIS-8 prefers space; the thin lines between modules save about 10 points each.
- **Not designed yet:** grid and folder tree, dialogs, messages, empty and loading views, metadata panel, high contrast, large text and reduced motion.
- **Light theme.** None is proposed: Develop needs a neutral, stable environment.

## Validation

On Paolo's monitor: check that the greys look neutral and that one line per adjustment is comfortable to use. The [review checklist](reference/ux/review-checklist.md) applies to each screen. Aesthetic approval is Paolo's.
