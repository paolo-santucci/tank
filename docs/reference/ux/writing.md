# Interface writing

Summary: wording, terminology and translation. Source strings are in US English and always pass through localization, as `AGENTS.md` requires.

## Style

- **WRI-1. Short, neutral and concrete.** Avoid "you" and "my" where the sentence works without them. `hig` [hig-writing](sources.md#hig-writing)
- **WRI-2. Buttons and commands are specific verbs:** Move, Export, Reset. `hig` [hig-buttons](sources.md#hig-buttons)
- **WRI-3. Capitalisation in English:** header style for buttons, menus, tooltips, titles and switches; sentence style for field labels, sliders, check boxes and messages. Italian uses sentence style throughout. `hig` [hig-writing](sources.md#hig-writing) `inference` for Italian
- **WRI-4. An ellipsis means more input is needed** before the action happens. `hig` [hig-writing](sources.md#hig-writing)
- **WRI-5. No final full stop** in labels and single short messages. `hig` [hig-writing](sources.md#hig-writing)
- **WRI-6. No "e.g." or "i.e.",** and no sentence assembled from several controls: it cannot be translated. `hig` [hig-writing](sources.md#hig-writing)

## Terminology

- **WRI-7. Use the photographer's word** if there is one: "exposure", not "linear gain". `guide` [nng-heuristics](sources.md#nng-heuristics)
- **WRI-8. One concept, one word, everywhere:** interface, help, MCP output and documentation. `guide` `inference` [nng-heuristics](sources.md#nng-heuristics)
- **WRI-9. Algorithm names are secondary information.** Show them where an expert needs them, after the effect. `inference`
- **WRI-10. Keep critical pairs distinct:**

| Distinguish | From |
| --- | --- |
| Remove from library | Move to trash |
| Development (saved instructions) | Export (a new file) |
| Camera preview | Tank's render |
| Camera profile | Monitor profile, print profile |
| Module disabled | Module off for this photograph |

The names are examples to settle in the specification.

- **WRI-11. Units and signs are always explicit:** "+0.3 EV", "5200 K". `inference`

## Messages

- **WRI-12. An error says what happened, what is safe and what to do.** For example: "3 photos not moved. The disk “Archive” is full. The originals are still in “2026 Dolomites”". `guide` [nng-heuristics](sources.md#nng-heuristics)
- **WRI-13. Do not blame, joke or dramatise** about photographs. `inference`
- **WRI-14. Warnings name the consequence,** not the internal state. Prefer "Colours may be inaccurate on this screen" to "ICC lookup failed", with the detail on request. `inference`

## Translation

- **WRI-15. Leave room for longer text** and never fix a control's width to the English label. `hig` [hig-buttons](sources.md#hig-buttons)
- **WRI-16. Use the locale for dates, decimals and plurals.** `inference`
- **WRI-17. Add a note for translators** to ambiguous words such as "Exposure", "Develop" and "Library". `inference`
