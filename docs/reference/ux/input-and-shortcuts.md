# Input and shortcuts

Summary: keyboard, pointer, scroll and touch. Conflicts between photo habits and GNOME are treated in [convention-conflicts](convention-conflicts.md).

## Keyboard

- **INP-1. Every action works from the keyboard,** including moving files, curves and pickers. `hig` `standard` [hig-keyboard](sources.md#hig-keyboard), [wcag-dragging](sources.md#wcag-dragging)
- **INP-2. With libadwaita, use the GNOME standard shortcut when one exists:** Ctrl+Z and Shift+Ctrl+Z, Ctrl+A, Ctrl+F, Ctrl+comma, F9 for a side pane, F10 for the menu, Ctrl+? for the shortcut list, Alt+Left for Back. `hig` [hig-keyboard-reference](sources.md#hig-keyboard-reference)
- **INP-3. Never use Super, and do not use Alt for shortcuts,** except the standard ones. Alt belongs to access keys. `hig` [hig-keyboard](sources.md#hig-keyboard)
- **INP-4. Tab moves focus.** Do not assign another function to it. `hig` [hig-keyboard](sources.md#hig-keyboard)
- **INP-5. Single-letter shortcuts are allowed with conditions.** They must be possible to turn off or remap, or work only while the related area has focus, and they must not fire while text is being typed. `standard` [wcag-character-keys](sources.md#wcag-character-keys)
- **INP-6. Give shortcuts to frequent actions first,** reachable with one hand where possible, because the other is on the pointer. `hig` [hig-keyboard](sources.md#hig-keyboard)
- **INP-7. Shortcuts are discoverable:** listed in one dialog by section, and shown in menus and tooltips. `hig` `guide` [hig-keyboard-reference](sources.md#hig-keyboard-reference), [nng-complex-apps](sources.md#nng-complex-apps)
- **INP-8. Test shortcuts on an Italian keyboard.** Brackets, slash and backslash need modifiers or sit elsewhere. `inference`

### Habits from photo software

Lightroom Classic uses G for grid, E for single view, D for Develop, Space or Z for zoom, Y and backslash for before/after, L to dim the interface, F for full screen and the arrows to change photograph. `convention` [lightroom-shortcuts](sources.md#lightroom-shortcuts) Use the list to recognise habits, not as a target to copy.

## Pointer

- **INP-9. Primary click selects or activates; secondary click opens a context menu only.** `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)
- **INP-10. Nothing essential depends on hover, double-click, the middle button or a context menu alone.** `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)
- **INP-11. Esc cancels the operation in progress,** then closes what is temporary. `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)
- **INP-12. Small, precise targets accept imprecise movements.** The active area of a slider or curve point can be larger than its drawing. `inference`

## Scroll, touch and tablets

- **INP-13. The same gesture means the same thing in the same kind of view.** Scrolling and panning views are defined in [image-canvas](image-canvas.md), CAN-6. `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)
- **INP-14. Three- and four-finger gestures belong to the system.** `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)
- **INP-15. Support touchpad pinch on the image.** `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)
- **INP-16. Graphics tablets need special care** only once local editing tools exist; basic use must already work with a pen. `inference`
