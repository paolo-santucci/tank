# Exploration, comparison and history

Summary: a photographer rarely knows the final look in advance. The interface must make trying, comparing and going back cheap.

## What research shows

- Professional image toners compared by undoing and redoing quickly, alternating between detail and the whole picture. `study` [terry-mynatt-2002-cc](sources.md#terry-mynatt-2002-cc)
- Undo alone is a weak tool for variants: only one version exists at a time, and a good one can be lost. `study` [terry-mynatt-2002-cc](sources.md#terry-mynatt-2002-cc), [terry-2004](sources.md#terry-2004)
- Persistent previews of competing commands lower the cost of experimenting. `study` [side-views-2002](sources.md#side-views-2002)
- Side-by-side variants need stable names, and novel ways to switch between them were not discovered by users. `study` [terry-2004](sources.md#terry-2004)

The participants were few (three in each of the 2002 and 2004 studies), so treat these as well-argued indications.

## Undo

- **HIS-1. Everything that changes a development can be undone and redone,** with the standard shortcuts. `hig` [hig-keyboard-reference](sources.md#hig-keyboard-reference)
- **HIS-2. Group steps by intention.** One drag, one typed value or one preset is one step. `inference`
- **HIS-3. Say what is undone** when the effect may be off screen: "Exposure restored to 0.0 EV". `inference`
- **HIS-4. Define the scope of undo.** Undoing in Develop must not silently reverse a file move made earlier in the DAM. `inference`
- **HIS-5. Undo from the keyboard, the menu and an AI client is the same undo.** `inference` → [ai-assisted-use](ai-assisted-use.md)
- **HIS-6. Saving is automatic and visible.** Since the development is saved continuously, the user needs to see a failure to save, not a Save button. `inference`

## History

A persistent history is not part of the decided MVP functions. If it is specified:

- **HIS-7. Entries use the names shown in the interface,** with old and new values. `inference`
- **HIS-8. Going back does not destroy later steps without warning.** `study` `inference` [terry-mynatt-2002-cc](sources.md#terry-mynatt-2002-cc)

## Before and after

Comparison is a module planned after the MVP.

- **HIS-9. Press once or hold to see the earlier state at the same zoom and position.** Alternating in place is how professionals were seen to judge small changes. `study` [terry-mynatt-2002-cc](sources.md#terry-mynatt-2002-cc)
- **HIS-10. State what "before" means:** the camera's own rendering, the default development or the last opened state. `inference`
- **HIS-11. Label both sides in a split view.** `inference`

Until that module exists, switching a module off and on, and fast undo and redo, are the comparison tools. They must therefore respond immediately.

## Variants and presets

Several developments per photograph are outside the current draft specification. If they are considered:

- **HIS-12. Give variants persistent names and show them side by side.** `study` [terry-2004](sources.md#terry-2004)
- **HIS-13. Preview a preset or profile on the user's own photograph** before applying it. `study` `guide` [side-views-2002](sources.md#side-views-2002), [nng-complex-apps](sources.md#nng-complex-apps)
- **HIS-14. Say which controls a preset changes.** `inference`

## Leaving and returning

- **HIS-15. Reopening a photograph shows the same image.** If an algorithm has changed version, keep the old appearance until the user agrees to update, and let them compare. `inference`
