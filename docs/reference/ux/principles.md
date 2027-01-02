# UX principles

Summary: the ten principles behind the other pages, and the order that settles conflicts. Tank's own principles come from `README.md`; the evidence comes from the sources cited.

## Who the interface is for

Tank serves photographers who work on their own pictures for long sessions and care about colour and print. They know photography, not necessarily image science. This is an `inference` from the project goals, not the result of user research.

## Principles

- **PRI-1. The photograph comes first.** It gets the largest area, a neutral setting and no decoration competing with it. `hig` `inference` [hig-grid-views](sources.md#hig-grid-views), [hig-ui-styling](sources.md#hig-ui-styling) → [visual-design](visual-design.md), [image-canvas](image-canvas.md)
- **PRI-2. What is shown must be true.** Say when an image is a camera preview, a reduced-quality render, a soft proof or not colour-managed. Silence here leads to wrong edits. `guide` `inference` [nng-heuristics](sources.md#nng-heuristics) → [colour-viewing-and-proofing](colour-viewing-and-proofing.md)
- **PRI-3. Nothing the user does can quietly damage work.** Make actions reversible, name consequences, report partial failures. `hig` `guide` [hig-principles](sources.md#hig-principles), [nng-confirmation](sources.md#nng-confirmation) → [file-safety](file-safety.md)
- **PRI-4. Adjusting is direct.** The image answers while the control moves. `guide` [nng-time-scales](sources.md#nng-time-scales), [nng-sliders-knobs](sources.md#nng-sliders-knobs) → [adjustment-controls](adjustment-controls.md)
- **PRI-5. Trying is cheap.** Developing a picture is exploration: support quick comparison and return, not just a path to a result known in advance. `study` [terry-mynatt-2002-cc](sources.md#terry-mynatt-2002-cc), [terry-2004](sources.md#terry-2004) → [exploration-and-history](exploration-and-history.md)
- **PRI-6. Simple entry, no low ceiling.** A first good result takes few controls; precision and depth are one step further. `guide` [shneiderman-2006](sources.md#shneiderman-2006), [hig-principles](sources.md#hig-principles) → [workspaces-and-modules](workspaces-and-modules.md)
- **PRI-7. Speak the photographer's language.** Name the visible effect before the algorithm. `guide` `hig` [nng-heuristics](sources.md#nng-heuristics), [hig-writing](sources.md#hig-writing) → [writing](writing.md)
- **PRI-8. Familiar where it is free.** Use the conventions of photo software and of the chosen toolkit's platform (GNOME's with libadwaita) unless departing from them brings a demonstrable gain. `guide` [nng-heuristics](sources.md#nng-heuristics) → [convention-conflicts](convention-conflicts.md)
- **PRI-9. Everyone can operate it.** Every action works from the keyboard, and no information depends on colour, hover or sound alone. `standard` `hig` → [accessibility](accessibility.md)
- **PRI-10. Beauty comes from restraint and finish.** Alignment, spacing, typography, smooth response and quiet colour, rather than ornament. Aesthetic quality is judged by Paolo on real screens. `inference` → [visual-design](visual-design.md)

## When principles conflict

Apply them in this order:

1. Safety of the photographs and of the user's work (PRI-3).
2. Truth of the displayed image (PRI-2).
3. Accessibility (PRI-9).
4. Responsiveness of the main task (PRI-4).
5. Clarity and simplicity (PRI-6, PRI-7).
6. Platform convention, then photo-software convention (PRI-8).
7. Visual preference (PRI-10).

The order is a proposal (`inference`). Beauty is last only as a tie-breaker: it is still a core principle, and a correct but ugly screen is not finished.

## Questions to ask of any screen

1. What is the one thing the user is doing here?
2. Which elements serve it, and can the others move one step away?
3. Is the picture large, truthful and undisturbed?
4. What happens if the user gets it wrong?
5. Can it be done without a pointer?
