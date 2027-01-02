# Where conventions conflict

Summary: known clashes between photo-software habits, the GNOME HIG and Tank's needs. Each row gives both sides and a **suggested direction, which is a proposal**. Discuss these during specification. The GNOME side counts as a constraint [only if libadwaita is chosen](index.md#when-the-gnome-hig-applies); with another toolkit, keep the accessibility arguments and reconsider the rest.

| ID | Photo-software habit | GNOME or accessibility | Suggested direction |
| --- | --- | --- | --- |
| **CNF-1** | Single letters for views, zoom and comparison [lightroom-shortcuts](sources.md#lightroom-shortcuts) | The HIG prefers Ctrl plus a letter [hig-keyboard](sources.md#hig-keyboard); WCAG asks that single letters can be turned off, remapped or limited to focus [wcag-character-keys](sources.md#wcag-character-keys) | Ctrl shortcuts for everything standard; a small set of single letters active on grid and canvas, which can be turned off |
| **CNF-2** | Tab hides the panels [lightroom-shortcuts](sources.md#lightroom-shortcuts), [darktable-layout](sources.md#darktable-layout) | Tab moves focus [hig-keyboard](sources.md#hig-keyboard) | Keep Tab for focus; F9 for the side pane, another key for all panels |
| **CNF-3** | Double-click opens a photograph or resets a slider [darktable-controls](sources.md#darktable-controls) | Avoid double-click for actions [hig-pointer-touch](sources.md#hig-pointer-touch) | Allow it as an extra; Return, a button or a menu does the same |
| **CNF-4** | Dark interface | Light by default, dark acceptable for image apps [hig-ui-styling](sources.md#hig-ui-styling) | Dark by default, respect an explicit light preference, neutral surround chosen separately |
| **CNF-5** | Strong accent on active controls | System accent colour followed by default [libadwaita-source](sources.md#libadwaita-source) | Follow the system accent in DAM and dialogs; near the image, test a neutral treatment |
| **CNF-6** | Many dense panels at both sides | Few panes, roomy controls, sidebars discouraged with immersive content [hig-adaptive](sources.md#hig-adaptive), [hig-sidebars](sources.md#hig-sidebars) | At most one panel per side, both can be hidden; compact spacing only in adjustment panels |
| **CNF-7** | Permanent Ctrl and Shift selection | A selection mode with check boxes [hig-selection](sources.md#hig-selection) | Keyboard modifiers as in file managers, with check boxes for touch if needed |
| **CNF-8** | Controls floating over the image | Accepted for viewing, warned against for editing [hig-overlaid](sources.md#hig-overlaid) | Overlays in the DAM's single view at most; none over the image in Develop |
| **CNF-9** | Wheel over a slider changes it [darktable-controls](sources.md#darktable-controls) | No HIG rule found | Scroll the panel; change a value only with focus or a modifier |
| **CNF-10** | Confirmation before deleting | Undo preferred, confirmation accepted [hig-dialogs](sources.md#hig-dialogs) | Open: see [file-safety](file-safety.md) |
| **CNF-11** | Wheel scrolls the grid and zooms the image | Different rules for scrolling and panning views [hig-pointer-touch](sources.md#hig-pointer-touch) | No real conflict: follow the HIG in each view |
| **CNF-12** | Interface text in capitals, tiny labels | No all-caps, scalable text [hig-typography](sources.md#hig-typography) | Follow the HIG |

## Deciding a new conflict

1. Does one side risk a photograph, mislead about the image or exclude someone? It loses.
2. Can both be supported without confusion? Make the accessible one the main route and the habit an extra.
3. Otherwise prefer the conventions of the chosen toolkit's platform, unless a test with real photographs shows a clear gain.
4. Add a row here, and record the choice in the specification or an ADR once Paolo has decided.
