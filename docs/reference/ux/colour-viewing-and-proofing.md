# Colour viewing and proofing

Summary: how the interface affects the judgement of tone and colour, and how to present colour management honestly. It concerns presentation; the engine's rules are in `AGENTS.md` and the specifications.

## The surround changes the picture

- The surround alters perceived lightness contrast. One study of pictures found corrections smaller than older models predicted: a ratio of about 1.16 between light and dark surround, 1.06 between average and dark. `study` [daniels-1997](sources.md#daniels-1997)
- darktable documents the practical risk: against a dark interface an image looks brighter and flatter, so users tend to make images too dark and push contrast and saturation too far. Its colour assessment mode shows the image smaller, with a white border inside a mid-grey one. `convention` [darktable-colour-assessment](sources.md#darktable-colour-assessment)
- Television practice uses a neutral surround at about 10% of reference white. That is a video standard, not a print one. `standard` [smpte-rp166](sources.md#smpte-rp166)
- Coloured surrounds pull the perceived neutral towards themselves. `study` [rosen-2008](sources.md#rosen-2008)

ISO 3664 and ISO 12646 cover viewing conditions for prints and displays in graphic arts. They are paid documents and **have not been read for this wiki**. Obtain them before fixing numeric values for proofing.

## Rules for the surround

- **COL-1. The image surround is achromatic.** `study` [rosen-2008](sources.md#rosen-2008)
- **COL-2. Offer a mid-grey surround for judging,** reachable in one action, even if the interface is dark. `convention` [darktable-colour-assessment](sources.md#darktable-colour-assessment)
- **COL-3. Give a white reference when print is the target.** A white edge helps to judge highlights against paper. `convention` [darktable-colour-assessment](sources.md#darktable-colour-assessment)
- **COL-4. Offer few named levels** rather than a free colour. Experts disagree on one best grey, so the default is a decision to test. `inference` [colorsync-surround](sources.md#colorsync-surround)
- **COL-5. The surround is colour-managed too** and does not change with theme, hover or selection. `inference`

## Truthful display

- **COL-6. Show which monitor profile is in use,** and say when none is available. `inference`
- **COL-7. Warn through a persistent state, not a passing message,** when what is shown is not colour-managed. Keep it specific and quiet: it must not train the user to ignore it. `hig` `inference` [hig-banners](sources.md#hig-banners)
- **COL-8. Recheck when the window moves to another monitor.** `inference`
- **COL-9. Thumbnails and the large image agree,** or the interface marks why they differ. `inference`
- **COL-10. Verify the GTK route before relying on it.** As of 2027-01-01, GTK's development source enables the Wayland colour-management protocol only through a debug option, and its public colour-state API offers named and CICP-based states but no constructor from an ICC profile. A GNOME 50.1 user reported in July 2026 that only apps doing their own colour management looked right. Whether GNOME converts a tagged window to the monitor's ICC profile was not established. Test it in a prototype with a measuring instrument. [gtk-source](sources.md#gtk-source), [gnome-discourse-colour](sources.md#gnome-discourse-colour)

## Warnings

- **COL-11. Separate kinds of warning:** sensor saturation, clipping in the output, out of the monitor's gamut, out of the printer's gamut. They have different causes and remedies. `inference`
- **COL-12. Name the threshold and the space** to which a warning refers. `inference`
- **COL-13. Use pattern or outline as well as colour,** and choose a mark visible on any subject. `standard` [wcag-use-of-color](sources.md#wcag-use-of-color)

## Soft proofing

For the Print workspace and any proofing added to Develop.

- **COL-14. Proofing is a visible mode.** The image area carries a label with the profile and rendering intent in use. `guide` `convention` [nng-modes](sources.md#nng-modes), [darktable-soft-proof](sources.md#darktable-soft-proof)
- **COL-15. Show proof and original quickly in turn or side by side.** `convention` [krita-soft-proof](sources.md#krita-soft-proof)
- **COL-16. Keep paper-and-ink simulation separate from gamut simulation.** The first makes the picture look dull at once, so explain why, and use a surround consistent with paper white. `convention` `inference` [krita-soft-proof](sources.md#krita-soft-proof)
- **COL-17. Explain intents by their effect on the picture,** and let the user compare them on it. `inference`
- **COL-18. Do not promise a match.** A comparison is valid only if paper, screen and light agree; a test print remains necessary. `convention` [krita-soft-proof](sources.md#krita-soft-proof)
