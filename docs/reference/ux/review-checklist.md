# Review checklist

Summary: go through it before presenting a screen, a specification or an interface pull request. Report failures with the rule ID. Skip what does not apply and say so.

## Photographs and truth

- [ ] Can any action lose or alter a file or an edit without warning? (SAF, PRI-3)
- [ ] Are removal from the library and the trash impossible to confuse? (SAF-1)
- [ ] Does the interface say when the image is provisional, a camera preview, a proof or not colour-managed? (CAN-10, COL-7)
- [ ] Are surfaces near the image achromatic, with an assessment surround available? (COL-1, COL-2)

## Task and structure

- [ ] Is the main task of the view obvious, with the photograph dominant? (PRI-1, VIS-7)
- [ ] Does it work with optional modules disabled? (WRK-11, WRK-13)
- [ ] Is context kept when leaving and returning? (WRK-3, LIB-7)
- [ ] Is it usable at 1024×600 and on a very wide window? (WRK-10)

## Controls and feedback

- [ ] Does the preview follow the movement, and can values be typed, stepped and reset? (CTL-1, CTL-4, CTL-6)
- [ ] Is one gesture one undo step? (HIS-2)
- [ ] Is every wait, error and partial result explained, with the lightest suitable message? (FBK)
- [ ] Are empty, loading and unavailable views designed? (FBK-18, FBK-19)

## Access

- [ ] Every action by keyboard, with logical focus order and visible focus? (INP-1, ACC-6)
- [ ] Nothing depends on colour, hover, double-click or drag alone? (ACC-3, ACC-5, INP-10)
- [ ] Contrast, target size, large text, high contrast, reduced motion and screen reader checked? (ACC)

## Words and looks

- [ ] Photographer's terms, units, localizable strings, buttons that name the result? (WRI)
- [ ] Text aligned, figures steady, icons recognisable, no layout shift? (VIS)
- [ ] With libadwaita only: is every departure from GNOME deliberate and recorded? (CNF)

## Model access

- [ ] Same commands, limits and undo through MCP, with visible activity? (AI-3, AI-4, AI-10)

## Report

State what was checked and how: on a running build, a screenshot, a mock-up or only the text. An item that could not be checked stays open. Aesthetic approval is Paolo's.
