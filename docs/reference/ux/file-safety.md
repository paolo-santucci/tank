# File operations and safety

Summary: how the interface protects photographs when files are moved, renamed, removed or exported. The binding rules are in `AGENTS.md`, "Protecting photographs"; this page covers how to present them.

## Undo or confirmation

Confirmations are often clicked without being read, so undo is usually the better protection. Keep confirmation for serious consequences that undo does not cover. `hig` `guide` [hig-dialogs](sources.md#hig-dialogs), [nng-confirmation](sources.md#nng-confirmation)

| Action | Recoverable | Criterion |
| --- | --- | --- |
| Change a development | Yes | No confirmation, undo |
| Move or rename | Yes, if implemented with undo | Undo in a toast; confirm only if something unusual happens, such as a name conflict |
| Remove from library | Yes, the file stays | Undo; make clear that the file is not deleted |
| Move to trash | Yes, through the system | **Open.** The HIG accepts either confirmation or undo. Confirmation is stronger when several linked files go together; undo interrupts less |
| Overwrite on export | No | Always confirm, naming the file |
| Permanent deletion | No | Tank does not offer it |

The draft specification proposes a confirmation for the trash. The choice belongs to the specification, not to this page.

## Rules

- **SAF-1. "Remove from library" and "Move to trash" never look alike.** Use different words and places, and no shared key. `inference`
- **SAF-2. Name the objects:** count, file names or thumbnails, and linked files such as XMP and the paired JPEG. `guide` [nng-confirmation](sources.md#nng-confirmation)
- **SAF-3. Buttons state the result,** such as "Move to Trash" and "Cancel"; never "Yes" and "OK". `hig` `guide` [hig-dialogs](sources.md#hig-dialogs), [nng-confirmation](sources.md#nng-confirmation)
- **SAF-4. Return does not trigger a destructive button,** and Esc cancels. `hig` [hig-dialogs](sources.md#hig-dialogs)
- **SAF-5. Resolve conflicts with the facts in view:** both files, dates, sizes, previews. Offer keep both, skip or cancel, with a clear scope for "apply to all". `inference`
- **SAF-6. Check before starting.** Report missing permission, lack of space or invalid names before the first file moves. `guide` [nng-heuristics](sources.md#nng-heuristics)
- **SAF-7. End with an account.** After a partial failure, list what moved and what did not, and where each file is now. `inference`
- **SAF-8. If there is no usable trash, say so and stop.** Explain which disk and why; never offer permanent deletion as an easy way out. `inference`
- **SAF-9. A drop shows its effect before release:** destination and number of photographs. Dropping on a folder moves files on disk, so it needs undo. `inference`
- **SAF-10. Interrupted work is explained at the next start,** with its state and the next step. `inference`
- **SAF-11. Originals are visibly safe.** In export, show the destination and the new name, and do not suggest the original as a target. `inference`
- **SAF-12. Reserve alarming colour and words for real risk.** If everything warns, nothing does. `guide` [nng-confirmation](sources.md#nng-confirmation)

See also [writing](writing.md) for messages and [ai-assisted-use](ai-assisted-use.md) for actions requested by a model.
