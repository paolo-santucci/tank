# GNOME HIG digest

Summary: the GNOME rules most relevant to Tank, paraphrased from the HIG source at commit `97028ea` (2026-06-20), read on 2027-01-01. The [live HIG](https://developer.gnome.org/hig/) is the authority: check it for a rule that decides something. All rules here are `hig`, and they bind Tank [only if libadwaita is chosen](index.md#when-the-gnome-hig-applies).

## Four principles

1. Design for people: different abilities, cultures and devices.
2. Make it simple: one thing done well, with progressive disclosure; frequent actions near, rare ones farther.
3. Reduce effort: automate, cut steps, lower what must be remembered.
4. Be considerate: prevent mistakes, prefer undo to confirmation, do not interrupt. [hig-principles](sources.md#hig-principles)

## Structure

- **HIG-1.** Show central content in the existing window; avoid stacked secondary windows. [hig-navigation](sources.md#hig-navigation), [hig-windows](sources.md#hig-windows)
- **HIG-2.** A header bar holds few controls: main actions at the start, title or view switcher in the centre, menus at the end. Leave space to drag the window. Contents follow the current view. Give tooltips to its controls. [hig-header-bars](sources.md#hig-header-bars)
- **HIG-3.** The primary menu ends with Preferences, Keyboard Shortcuts, Help and About Tank. It contains neither Close nor Quit. Use a secondary menu for the view or photograph. [hig-menus](sources.md#hig-menus)
- **HIG-4.** A sidebar lists locations. A utility pane adds controls or information to the main view: at the left if it governs the view, at the right if it depends on it. F9 toggles it. [hig-sidebars](sources.md#hig-sidebars), [hig-utility-panes](sources.md#hig-utility-panes)
- **HIG-5.** The HIG advises against sidebars in apps with rich or immersive content, where they distract. See the conflict table. [hig-sidebars](sources.md#hig-sidebars)
- **HIG-6.** Popovers are small, at most about a third of the window, without a Close button. [hig-popovers](sources.md#hig-popovers)
- **HIG-7.** Restore window size when the app restores its view. Ctrl+W closes a window. [hig-windows](sources.md#hig-windows)

## Content

- **HIG-8.** Grids suit images; lists and columns suit metadata and sorting. The same collection can offer both. [hig-grid-views](sources.md#hig-grid-views), [hig-lists](sources.md#hig-lists)
- **HIG-9.** Boxed lists suit small, fixed sets such as preferences, not a library. [hig-boxed-lists](sources.md#hig-boxed-lists)
- **HIG-10.** An empty view explains itself and offers an action. [hig-placeholders](sources.md#hig-placeholders)

## Controls

- **HIG-11.** One highlighted button, suggested or destructive, per view. [hig-buttons](sources.md#hig-buttons)
- **HIG-12.** Outside header bars, a button has an icon or a label, not both. [hig-buttons](sources.md#hig-buttons)
- **HIG-13.** Menus have three to twelve items and no nested submenus. [hig-menus](sources.md#hig-menus)
- **HIG-14.** Drop-downs have at least three options. [hig-drop-downs](sources.md#hig-drop-downs)
- **HIG-15.** Sliders give live feedback; link a number field when precision matters. [hig-sliders](sources.md#hig-sliders)
- **HIG-16.** Invalid actions are insensitive instead of failing after the click. [hig-buttons](sources.md#hig-buttons)

## Dialogs

- **HIG-17.** Only in response to a user action, always attached to a window. Cancel comes first; the affirmative button is a specific verb. Return never confirms something irreversible. [hig-dialogs](sources.md#hig-dialogs)

## Style

- **HIG-18.** Use standard widgets, style classes and colour variables. Custom styling costs maintenance and accessibility. [hig-ui-styling](sources.md#hig-ui-styling)
- **HIG-19.** Support light, dark and high contrast. [hig-ui-styling](sources.md#hig-ui-styling)

## What the HIG does not cover

It has no specific guidance on photo development panels, histograms, curves, colour-critical surrounds, soft proofing, modular applications or AI clients. For these use the other pages, and do not present their rules as GNOME's.
