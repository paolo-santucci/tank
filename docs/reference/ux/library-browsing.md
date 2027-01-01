# Library browsing

Summary: how people find and choose photographs, and what it means for the grid, the folder tree and selection. For file operations see [file-safety](file-safety.md).

## What research shows

- People mostly find a picture by recalling the event and opening its dated, named folder. Searching for one specific photograph was rare in a field study of 12 home users. `study` [kirk-2006](sources.md#kirk-2006)
- In a six-month study with 13 participants, nearly all the benefit of digital management came from folders, thumbnails and timelines. Content-based search and voice annotation were rarely used. `study` [rodden-wood-2003](sources.md#rodden-wood-2003)
- Choosing is a comparison between near-identical neighbours, repeated at several moments: after download, before sharing, before printing. `study` [kirk-2006](sources.md#kirk-2006)
- People cannot always explain why a picture is "the best", go through a set several times and avoid moving pictures out of their folder just to mark a choice. `study` [pixaura](sources.md#pixaura)

These are home users in the 2000s with smaller collections. Use the findings as a starting point for a photographer with a large RAW library, not as proof.

## Grid

- **LIB-1. Default to capture time order.** It puts the event and its near-duplicates together. `study` [kirk-2006](sources.md#kirk-2006) The HIG prefers the order most useful to users. `hig` [hig-grid-views](sources.md#hig-grid-views)
- **LIB-2. Thumbnails dominate; chrome recedes.** Show name and status sparingly; put the rest in the information panel. `hig` [hig-grid-views](sources.md#hig-grid-views)
- **LIB-3. Keep the aspect ratio.** Do not crop thumbnails to squares by default: framing is part of the judgement. `inference`
- **LIB-4. Let the user change thumbnail size continuously,** keeping the focused photograph in view while it changes. `convention` `inference`
- **LIB-5. Scrolling never waits for images.** Reserve the cell, show a placeholder, then the thumbnail, without shifting the layout. `inference` → [feedback-and-performance](feedback-and-performance.md)
- **LIB-6. Show status with shape as well as colour:** developed, unreadable, missing, camera preview. Use few marks, each explained. `standard` `inference` [wcag-use-of-color](sources.md#wcag-use-of-color)
- **LIB-7. Keep position.** Returning to a folder restores scroll position and selection. `inference`

## Folder tree

- **LIB-8. Show the real folder structure,** because it carries the user's own memory of events. `study` [kirk-2006](sources.md#kirk-2006)
- **LIB-9. Distinguish an absent disk from an empty folder.** `inference`
- **LIB-10. State clearly when a view includes subfolders,** since it changes both counts and the meaning of "select all". `inference`
- **LIB-11. Use the same tree as a drop target and offer a command too.** Dragging must never be the only way. `standard` [wcag-dragging](sources.md#wcag-dragging)

## Selection

- **LIB-12. Show the number of selected photographs** and keep it visible while scrolling, especially before a file operation. `hig` [hig-selection](sources.md#hig-selection)
- **LIB-13. Separate focus, selection and the open photograph** visually. Confusing them leads to edits on the wrong picture. `inference`
- **LIB-14. Support range and additive selection from pointer and keyboard.** Any dedicated selection mode comes in addition. The HIG reserves that mode for intensive work with at least three actions. `hig` `convention` [hig-selection](sources.md#hig-selection)
- **LIB-15. Commands say what they act on,** for example "Move 24 Photos…". `guide` [nng-confirmation](sources.md#nng-confirmation)

## Comparing and choosing

Rating, tags, pick and reject, filters, search and side-by-side comparison come after the MVP. When they are specified:

- **LIB-16. Keep tentative choices reversible and in place.** Let the user mark "maybe" without moving files. `study` [pixaura](sources.md#pixaura)
- **LIB-17. Compare at the same zoom and position** for neighbouring shots. `inference`
- **LIB-18. Move on fast.** One key marks and another advances; the interface must not force a mouse trip per picture. `convention` `inference`
- **LIB-19. Search is live, tolerant and never the only way in.** `hig` [hig-search](sources.md#hig-search)

## Information panel

- **LIB-20. Group metadata by the photographer's questions:** when, with what, how exposed, where. Show units, and mark missing values as missing. `inference`
- **LIB-21. Show location data deliberately.** It is sensitive, so never expose it by accident in exports or to a model. `inference` → [ai-assisted-use](ai-assisted-use.md)
- **LIB-22. Read-only fields look read-only.** `inference`
