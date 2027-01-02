# Image canvas

Summary: the area that shows one photograph, in the DAM's single view and in Develop.

- **CAN-1. The image takes the largest area** and resizes smoothly with the window. `inference` PRI-1
- **CAN-2. Keep a neutral margin** between image and interface, so edges and tones can be judged. → [colour-viewing-and-proofing](colour-viewing-and-proofing.md) `convention` [darktable-colour-assessment](sources.md#darktable-colour-assessment)
- **CAN-3. Offer two instant states, fit and 100%,** with one action to switch between them. Zooming from the pointer keeps the point under it still. `convention` `inference` [lightroom-shortcuts](sources.md#lightroom-shortcuts)
- **CAN-4. Define 100% precisely:** one image pixel for one physical screen pixel, also on scaled displays. Show the zoom level. `inference`
- **CAN-5. Keep zoom and position when moving to the next photograph** if the user is comparing; make the behaviour predictable. `inference`
- **CAN-6. In a view that pans, wheel zooms and drag pans.** In a view that only scrolls, wheel scrolls and Ctrl+wheel zooms. Do not mix the two models on one surface. `hig` [hig-pointer-touch](sources.md#hig-pointer-touch)
- **CAN-7. Do not cover the picture with controls during adjustment.** The HIG itself warns against overlaid controls that hide the effect of an edit. `hig` [hig-overlaid](sources.md#hig-overlaid)
- **CAN-8. Overlays are temporary, labelled and never baked in.** Guides, warnings and masks turn off with the key that turned them on, and do not appear in exports. `inference`
- **CAN-9. A tool that changes the pointer's meaning is a mode.** Show it through the pointer and the active tool button, and leave it with Esc. This applies to the white-balance picker. `guide` `hig` [nng-modes](sources.md#nng-modes), [hig-pointer-touch](sources.md#hig-pointer-touch)
- **CAN-10. Say which image this is.** Camera preview, provisional render and final render need a discreet, consistent marker; a colour shift without an explanation looks like a bug. `inference` PRI-2
- **CAN-11. Full screen removes everything but the photograph,** and leaves with Esc. `convention` `inference`
- **CAN-12. Changing photograph never flashes white or black.** Keep the last frame or the neutral background until the new image is ready, and never show the old photograph with the new one's data. `inference`

Related: [adjustment-controls](adjustment-controls.md), [input-and-shortcuts](input-and-shortcuts.md), [feedback-and-performance](feedback-and-performance.md).
