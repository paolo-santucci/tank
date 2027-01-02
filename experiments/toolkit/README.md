# Toolkit trial

The same Develop screen in craft-ui, libcosmic and libadwaita, for the "Toolkit" question of the [MVP specification](../../docs/specs/mvp.md#decided-by-experiment). **No toolkit is chosen here.** Paolo judges look, fluidity and greys on the reference laptop; this page records what could be measured without it.

![craft-ui](screenshots/craft.png)
![libcosmic](screenshots/cosmic.png)
![libadwaita](screenshots/adwaita.png)

## What was built

One screen of the Develop workspace: the photograph, the white balance, exposure, colour profile and tone modules, undo, Fit and 100%, white border, hidden panel, Italian and English. The photograph is synthetic, and the "development" is a stand-in computed on the CPU, identical in the three programs (`trial-core`), so that only the toolkits differ. It says nothing about Tank's engine or tone mapper.

Not built: the DAM grid, dialogs, touch, and any engine on Vulkan. The grid is the largest gap, because fluidity up to 100,000 photographs (DAM-25) depends on it.

"craft-ui" is read as the interface library of [storytold/craft-libs](https://github.com/storytold/craft-libs); Paolo has still to confirm that it is the one meant. The `craft-ui` on crates.io is a third-party fork and `craft_gui` is unrelated.

## Results

Versions: craft-libs `2f63903` (2027-01-02), libcosmic `c1ca501` (2026-12-31), GTK 4.24.2 with libadwaita 1.10.0 from the GNOME 51 runtime. Checked on 2027-01-02.

### Behaviour, tested on the running programs

| | craft-ui | libcosmic | libadwaita |
| --- | --- | --- | --- |
| Name, number and slider in one control (CTL-4) | Ready made | Composed by hand | Composed by hand |
| Wheel over a slider scrolls the panel (CTL-8) | Yes | Yes | Only with an extra event controller |
| One drag is one undo step (HIS-2) | Yes, the control reports the end | Yes, the control reports the end | Yes, but the end must be watched separately |
| Double click resets (CTL-6) | Yes, built in | Yes, written by hand | Yes, written by hand |
| Sliders by keyboard alone (INP-1, ACC-6) | Yes | **No**: no focus; arrows work only under the pointer | Yes |
| Screen reader (ACC) | Full tree with names and values, once the program enables it | **Only an empty window** | Full tree with names, values and units |
| Usable at 1024×600 (WRK-10) | Yes, the panel scrolls | Yes, the panel scrolls | Yes, the panel scrolls |
| Photograph always on screen | Yes | Only with a custom GPU widget: the stock one drops large pictures while they upload | Yes |

The missing screen reader support in libcosmic is also [reported upstream](https://github.com/pop-os/libcosmic/issues/1429) for text fields.

### Colour and greys

- All three put the 24 code values of `--chart` on screen unchanged, the #777777 surround and #686868 panel included. Neutral greys are therefore possible in each (COL-1, COL-2).
- libcosmic picks text colours from its own theme and needed overrides to stay neutral.
- **None of the three adapts the photograph to the monitor profile by itself.** Tank must convert the preview with LittleCMS whichever is chosen.
  - craft-ui and libcosmic: no colour management protocol found in the code; 8-bit surfaces only.
  - libadwaita: GTK can describe a picture's colour space to the compositor, but on Wayland only with the debug option `GDK_DEBUG=color-mgmt`, and not from an ICC profile. It can use floating-point surfaces.
- How to obtain the monitor profile inside the Flatpak (PRE-5) is still open for all three.

### Speed

Exposure changes on every frame; 1056×704 preview; Flatpak build; two runs of 150 frames. **There is no GPU here: everything is drawn in software on 4 cores, so these figures do not predict the laptop, not even the ranking.** They show that the harness works and give a floor.

| | craft-ui | libcosmic | libadwaita |
| --- | --- | --- | --- |
| Frame interval, median (ms) | 41–45 | 20–22 | 37–40 |
| Frame interval, 95th percentile (ms) | 46–49 | 23–25 | 40–42 |
| CPU per frame without the picture (ms) | 50–57 | 25–28 | 39–41 |
| First frame (ms) | 860–980 | 940–1140 | 1100–1350 |
| Resident memory (MB) | 235–257 | 251–257 | 293–308 |

About 10 ms of each interval are the stand-in development. `trial-bench` repeats the measurement on the laptop.

### Dependency report

| | craft-ui | libcosmic | libadwaita |
| --- | --- | --- | --- |
| Licence | MIT or Apache-2.0 | MPL-2.0, but not declared in its manifest; some dependencies declare none | LGPL-2.1 or later; Rust bindings MIT |
| Compatible with GPL-3.0-or-later | Yes | Apparently; the undeclared ones need checking before adoption | Yes |
| Stability promised | 0.1.0, no release tag published yet | "API is not stable yet"; 1.0.0 in the manifest, last tag 0.12 | Stable within a major version |
| How it is obtained | Git only, plus patched copies of egui, winit and six more crates that Tank would have to repeat | Git only, with its own fork of iced | Crates.io and the GNOME runtime |
| Crates in the lock file | 759 | 704, shared with libadwaita's trial | See left; about 78 in its own tree |
| Program size (MB) | 49 | 31 | 2, plus the shared runtime |
| Trial code (lines) | 438 | 863, of which 227 for the photograph | 865 |
| Virtualized grid for the DAM | `TileGrid`, not tried | None found | `GtkGridView`, not tried |
| GNOME HIG becomes binding | No | No | Yes |
| Cost of leaving it | High | High | High |

The cost of leaving is high for each because the interface code is written against it. The engine is unaffected: `AGENTS.md` keeps it free of toolkit types.

## Reading the results

These are observations, not a decision:

- **libadwaita** is the most mature and accessible, and the only one with a stability promise. Its price is the GNOME look, which the HIG then makes binding, and more work for dense adjustment panels.
- **craft-ui** already has the controls a photo editor needs and took half the code. Its price is youth: unreleased, with forks Tank would inherit.
- **libcosmic** drew fastest here, but today keyboard users cannot reach a slider and a screen reader finds nothing. Tank would have to fix both upstream or itself.

## Try it on the laptop

```sh
flatpak install --user tank-toolkit-trial.flatpak
flatpak run --command=craft-trial   io.github.paolo_santucci.TankTrial
flatpak run --command=cosmic-trial  io.github.paolo_santucci.TankTrial
flatpak run --command=adwaita-trial io.github.paolo_santucci.TankTrial
```

They also appear in the application menu as "Tank: craft-ui", "Tank: libcosmic" and "Tank: libadwaita". The package has no network access and sees no files. To use a PNG, JPEG or TIFF of yours, allow that file alone, read only:

```sh
flatpak run --filesystem=/path/photo.jpg:ro --command=craft-trial \
  io.github.paolo_santucci.TankTrial --image /path/photo.jpg
```

Keys: `Z` zoom, `B` white border, `H` panel, `Ctrl+Z` and `Ctrl+Shift+Z`.

What to judge: the look of the panel next to a photograph; whether exposure follows the hand without lag; whether greys look neutral, `--chart` included; text size and sharpness. The colours are not adapted to the monitor in any of the three, so compare them with each other, not with another program.

For the timings, leave the windows in sight and do not touch the mouse:

```sh
flatpak run --command=trial-bench io.github.paolo_santucci.TankTrial | tee toolkit-bench.json
```

On a 60 Hz display a median near 16.7 ms means that the toolkit keeps up; the CPU time per frame then tells them apart.

## Build

The binaries must be built in `org.gnome.Sdk//51` with the `rust-stable` extension. `craft-trial` is a workspace of its own, because its patches would change the dependencies of the others.

```sh
cargo build --release                                       # libcosmic and libadwaita
cargo build --release --manifest-path craft-trial/Cargo.toml
flatpak/package.sh DIRECTORY_WITH_THE_THREE_BINARIES tank-toolkit-trial.flatpak
./check-chart.py SCREENSHOT.png                             # a screenshot of --chart
```

## Limits

- Behaviour was tested on Wayland under Weston, libadwaita's on X11, all with software rendering. GNOME, KDE and COSMIC sessions were not available.
- Checked against the [review checklist](../../docs/reference/ux/review-checklist.md) on the running build: photograph and surround, controls, undo, keyboard, screen reader tree, 1024×600, units and language. Not checked: high contrast, large text, reduced motion, a real screen reader, empty and error views. MCP does not apply.
- The reset buttons and values that are disabled are deliberately dimmer than the text contrast rule asks of active text.
