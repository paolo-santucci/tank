# GNOME widget map

Summary: candidate widgets for Tank's needs, useful [only if libadwaita is chosen](index.md#when-the-gnome-hig-applies). Checked on 2027-01-01 against the libadwaita source (release 1.10.0 in `NEWS`) and the HIG source. The HIG can lag behind the library, so confirm names in the [libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/) and [GTK](https://docs.gtk.org/gtk4/) documentation before coding, and check the minimum version of the chosen runtime.

| Need | Candidate | Note |
| --- | --- | --- |
| Main window | `AdwApplicationWindow` | |
| Workspace switcher | `AdwViewSwitcher` | `AdwViewSwitcherSidebar` is an alternative for many views |
| Overview to single photograph | `AdwNavigationView` | |
| Folder tree | `GtkListView` with a tree model | `AdwSidebar` (since 1.9) is for a set of locations; check its limits with deep trees |
| Panels beside the image | `AdwOverlaySplitView` | One split has one sidebar; two sides need nesting or a custom layout |
| Photo grid | `GtkGridView` | Uniform cells, recycled; test with the real library size and with LIB-3 |
| Filmstrip | Horizontal `GtkListView` | |
| Image canvas | Custom widget | Needs its own accessibility and colour management |
| Slider | `GtkScale` | Check wheel behaviour (CTL-8) and fine steps (CTL-5) |
| Number | `GtkSpinButton` or entry | `AdwSpinRow` fits preferences better than a dense panel |
| Exclusive choice | `AdwToggleGroup` (since 1.7) | |
| Profile list | `GtkDropDown` | Supports search |
| Collapsible module | `GtkExpander` or custom header | `AdwExpanderRow` is for boxed lists |
| Undoable result | `AdwToast` | |
| Lasting state | `AdwBanner` | One short title and one optional button |
| Confirmation | `AdwAlertDialog` | |
| Waiting | `AdwSpinner`, `GtkProgressBar` | |
| Empty view | `AdwStatusPage` | |
| Preferences, About | `AdwPreferencesDialog`, `AdwAboutDialog` | Their window versions are deprecated, although the HIG still names them |
| Shortcut list | `AdwShortcutsDialog` (since 1.8) | |
| Layout by window size | `AdwBreakpoint` | |
| Theme | `AdwStyleManager` | `prefer-dark` still respects an explicit light preference |
| Steady figures | `.numeric` style class | Tabular figures |

[libadwaita-source](sources.md#libadwaita-source), [hig-utility-panes](sources.md#hig-utility-panes), [hig-ui-styling](sources.md#hig-ui-styling)

The notes on fit are an `inference` from documentation: none of these widgets has been tried in Tank. Three need a prototype before they are relied on: the grid with a large library, the custom canvas, and a dense panel of sliders.

## Known limits to check

- Colour management of the canvas: [COL-10](colour-viewing-and-proofing.md#truthful-display).
- The standard controls are roomy. Making them compact requires custom styling, which the HIG asks to keep to a minimum.
- The Rust bindings may not expose the latest widgets at once.
