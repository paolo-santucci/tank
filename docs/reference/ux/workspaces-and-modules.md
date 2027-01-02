# Workspaces and modules

Summary: how to structure the window so that a modular application feels like one application. Tank has five planned workspaces; the MVP covers DAM and Develop.

## Switching workspace

- **WRK-1. Workspaces are peer views in one window.** Prefer changing the view to opening a window; the HIG advises it above all for the app's central content. `hig` [hig-navigation](sources.md#hig-navigation)
- **WRK-2. Three to five peers suit a view switcher; more suit a sidebar.** This is a rule of thumb. Two MVP workspaces sit below the range and five sit at its top, so test the switcher at both ends. `hig` [hig-view-switchers](sources.md#hig-view-switchers)
- **WRK-3. Switching keeps context.** Going to Develop and back restores folder, selection, scroll position and zoom. `guide` `inference` [nng-heuristics](sources.md#nng-heuristics)
- **WRK-4. The current workspace is always evident**, and commands that differ by workspace are not hidden behind an invisible mode. Show a mode in at least two ways. `guide` [nng-modes](sources.md#nng-modes)
- **WRK-5. Keep hierarchy shallow.** Overview to single item is one level, with Back in the usual place and the standard Back shortcut. `hig` [hig-navigation](sources.md#hig-navigation), [hig-browsing](sources.md#hig-browsing)

## Arranging panels

Existing RAW developers share a layout: image in the centre, navigation or information on one side, adjustments on the other, an optional filmstrip below. `convention` [darktable-layout](sources.md#darktable-layout), [lightroom-workspace](sources.md#lightroom-workspace)

- **WRK-6. Give each side one role and keep it.** Do not mix navigation and adjustments in one panel. `inference`
- **WRK-7. Every panel around the image can be hidden**, separately and all at once, and its state is remembered per workspace. `convention` [darktable-layout](sources.md#darktable-layout), [lightroom-workspace](sources.md#lightroom-workspace)
- **WRK-8. Hiding a panel never hides the only access to a needed function.** `inference`
- **WRK-9. Few panes.** Windows divided into many small panes adapt badly. Try a popover or progressive disclosure before adding a pane. `hig` [hig-adaptive](sources.md#hig-adaptive)
- **WRK-10. Support 1024×600 px** as the minimum desktop size. On wide windows, limit control width instead of stretching it. Tank need not fit a phone: the HIG asks it only of apps suited to one. `hig` [hig-adaptive](sources.md#hig-adaptive)

## Showing modules

- **WRK-11. Show enabled modules only.** A disabled module leaves no dead buttons, empty tabs or menu items. `inference` from Tank's modularity rules in `AGENTS.md`
- **WRK-12. Keep three states distinct:** disabled for the application, switched off for this photograph, and collapsed. They look different and use different words. `inference`
- **WRK-13. If a photograph uses a disabled module, say so** where the photograph is opened, with a way to enable the module. The result must not change silently. `inference` PRI-2
- **WRK-14. Limit what is visible at first.** Users complain that darktable shows many overlapping tools with little structure to guide newcomers. These are forum opinions, not measurements. `convention` [pixls-darktable-hard](sources.md#pixls-darktable-hard), [pixls-darktable-ui](sources.md#pixls-darktable-ui)
- **WRK-15. One obvious tool per job.** If two modules do similar work, explain the difference where they are chosen. In Tank the two tone renderers are alternatives, so a choice control must make using both impossible. `inference`
- **WRK-16. Say whether order matters.** If modules appear in an order different from the processing order, do not suggest that moving them changes the result. `inference`
- **WRK-17. Customisation has a good default and a way back.** Allow reordering or hiding only with a reset to the original layout. `guide` `convention` [nng-heuristics](sources.md#nng-heuristics), [captureone-workspace](sources.md#captureone-workspace)

## Preferences

- **WRK-18. Ask for a preference only when users truly differ.** Prefer deciding well, or remembering the last choice. `hig` `inference` [hig-principles](sources.md#hig-principles)
- **WRK-19. Enabling modules belongs in preferences**, with a one-line purpose for each and a statement of what changes. `inference`

See also [library-browsing](library-browsing.md), [adjustment-controls](adjustment-controls.md), [gnome-widgets](gnome-widgets.md).
