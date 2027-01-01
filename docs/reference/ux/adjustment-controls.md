# Adjustment controls

Summary: how sliders, numeric fields and module headers should behave. This is where users spend most of their time in Develop, so small defects multiply.

## Choosing the control

| Need | Control | Basis |
| --- | --- | --- |
| Approximate value in a fixed range, judged by eye | Slider | `hig` [hig-sliders](sources.md#hig-sliders) |
| Exact number | Numeric field or spin button | `hig` [hig-spin-buttons](sources.md#hig-spin-buttons) |
| Both, as in exposure or temperature | Slider linked to a numeric field | `hig` `guide` [hig-sliders](sources.md#hig-sliders), [nng-sliders-knobs](sources.md#nng-sliders-knobs) |
| Related values forming a shape | Curve or other 2D control, plus numeric access | `guide` [nng-sliders-knobs](sources.md#nng-sliders-knobs) |
| One of a few named options | Linked toggle buttons or radio buttons | `hig` [hig-buttons](sources.md#hig-buttons) |
| One of many profiles | Drop-down with text, searchable if long | `hig` `inference` [hig-drop-downs](sources.md#hig-drop-downs) |
| On or off | Switch | `hig` [hig-switches](sources.md#hig-switches) |

Avoid rotary knobs: they are hard to operate with a mouse. `guide` [nng-sliders-knobs](sources.md#nng-sliders-knobs)

## Slider behaviour

- **CTL-1. The preview follows the movement,** not the release. Aim for feedback within 0.1 s. `guide` `hig` [nng-sliders-knobs](sources.md#nng-sliders-knobs), [hig-sliders](sources.md#hig-sliders)
- **CTL-2. Always show the value,** with its unit, in figures of constant width. `inference`
- **CTL-3. Slider and number stay in step,** and each updates the other at once. `guide` [nng-sliders-knobs](sources.md#nng-sliders-knobs)
- **CTL-4. Dragging is never the only way.** Accept typing, arrow keys and a click on the track. `standard` [wcag-dragging](sources.md#wcag-dragging)
- **CTL-5. Offer finer and coarser steps** through a modifier or a dedicated gesture. darktable uses Ctrl for finer and Shift for coarser. `convention` [darktable-controls](sources.md#darktable-controls)
- **CTL-6. Reset one control, one module or the whole development.** Mark the default on the track. Double-click to reset is a habit in photo software, but it is hidden and awkward for some people, so also offer a visible or menu command. `guide` `convention` `hig` [nng-sliders-knobs](sources.md#nng-sliders-knobs), [darktable-controls](sources.md#darktable-controls), [hig-pointer-touch](sources.md#hig-pointer-touch)
- **CTL-7. Separate the usual range from the possible range.** The slider covers normal use; typing can go further, up to a technical limit that is stated. `convention` [darktable-controls](sources.md#darktable-controls)
- **CTL-8. Scrolling the panel must not change values.** A wheel movement over a slider is ambiguous inside a scrolling panel: require focus or a modifier, and test it. darktable does adjust on hover and scroll, so this departs from one known habit. `inference` [darktable-controls](sources.md#darktable-controls)
- **CTL-9. Equal movements should look about equally strong.** Choose a scale that suits the quantity: exposure in EV, for example. Verify it on images. `inference`
- **CTL-10. Direction is constant:** minimum at the start, maximum at the end, and "more" means visibly more of the named effect. `guide` [apple-sliders](sources.md#apple-sliders)
- **CTL-11. One drag is one undo step.** → [exploration-and-history](exploration-and-history.md) `inference`
- **CTL-12. Esc during a drag restores the value from before it.** `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)

## Numeric entry

- **CTL-13. Apply on Return or when focus leaves.** Accept the decimal separator of the user's locale. `hig` `inference` [hig-text-fields](sources.md#hig-text-fields)
- **CTL-14. An out-of-range value is explained, not silently altered.** `guide` `inference` [nng-heuristics](sources.md#nng-heuristics)
- **CTL-15. After typing, image shortcuts work again** without an extra click. A focused number field that swallows shortcuts is a known annoyance. `guide` [nng-sliders-knobs](sources.md#nng-sliders-knobs)

## Modules in the panel

- **CTL-16. A header shows name, on/off state, whether values differ from the default, and reset.** Keep the same order in all modules. `convention` `inference` [darktable-module-header](sources.md#darktable-module-header)
- **CTL-17. Opening a module does not switch it on.** `convention` [darktable-module-header](sources.md#darktable-module-header)
- **CTL-18. Essential controls first, advanced ones behind disclosure** in the same module. Do not hide a control whose non-default value affects the picture. `guide` `inference` [nng-complex-apps](sources.md#nng-complex-apps)
- **CTL-19. A control that cannot apply is insensitive and its reason is available.** `hig` `inference` [hig-buttons](sources.md#hig-buttons)
- **CTL-20. Keep controls still.** A change of value must not push other controls around under the pointer. `inference`
- **CTL-21. Group by photographic intention,** not by code structure. `guide` [nng-heuristics](sources.md#nng-heuristics)

## White balance

- **CTL-22. Offer temperature and tint first,** with "as shot" and a neutral picker. Users of darktable describe its less familiar white balance as confusing; this is opinion from a forum. `convention` [pixls-darktable-hard](sources.md#pixls-darktable-hard)
- **CTL-23. Show what the picker samples** and the result before it is committed. `inference`

## Tone mapper

- **CTL-24. Name controls after what they do to shadows, midtones and highlights.** Show the curve as explanation, not as the only way in. `inference`
- **CTL-25. Keep the parameters independent in feel.** If moving one visibly changes another region, the label or the curve must show it. `inference`
