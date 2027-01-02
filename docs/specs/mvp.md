# MVP specification

- Status: **approved by Paolo on 2027-01-02**
- This is the English version of the specification Paolo approved in Italian. Requirement codes are the same in both. If the two differ, report it.
- Approval covers the behaviour below. It does not authorize application code: that starts only when Paolo asks for it.

The MVP manages the files of a photo library, develops one RAW file at a time and exports a 16-bit TIFF. Questions settled by experiment are listed [at the end](#decided-by-experiment).

## Scope

| Area | In the MVP |
| --- | --- |
| DAM | Add and remove photographs; move, rename (also in batches, with variables) and delete files and folders; read EXIF; read and write XMP; directory tree, grid, single view |
| Develop | Demosaicing, white balance, exposure, colour profile, tone mapper, TIFF export |
| Formats in Develop | ORF, DNG (Apple ProRAW included), ARW, Sigma X3F in colour or monochrome, monochrome RAW |
| Formats in the DAM only | JPEG, TIFF |
| Access for language models | MCP server |

Later modules: rating, tags, pick and reject, filters and search, denoising, sharpening, lens correction, crop, copying adjustments, histogram, before/after comparison, multiple versions, soft proofing for paper. X3I files are a possible later evolution.

## Data and protection of photographs

- **DAT-1. Source of data.** The application always works from the database, which holds developments and history and also feeds the grid and the export. XMP files beside the photographs are the backup of saved versions.
- **DAT-2. No replacement.** No operation replaces an existing file. If a name is taken, the user skips it or adds a number; the choice can apply to all cases.
- **DAT-3. Moving between disks.** Copy the file, verify its content, and only then remove the original. An interruption always leaves at least one intact copy.
- **DAT-4. Complete writes.** A save happens in full or not at all.
- **DAT-5. Discrepancies.** If the XMP is newer than the database, ask whether to align the database with the file. If the database is newer, a mark shows that the XMP is out of date.
- **DAT-6. Untrusted files.** Images, XMP, DCP and ICC profiles are read in an isolated process without network access or write access to the library, within memory and time limits.
- **DAT-7. Database backup.** Copy the database once a day, on closing, and verify the copy. Keep 7 daily and 4 weekly copies in a folder the user chooses.
- **DAT-8. Alignment.** The question in DAT-5 appears only if Tank's own fields changed. Accepting it keeps the previous version in the history.
- **DAT-9. Originals untouched.** Tank never writes inside a photograph, not even its metadata.

## DAM workspace

### Library

- **DAM-1.** Folders or single files are added without copying or moving them.
- **DAM-2.** Removing photographs or folders from the library leaves files and XMP on disk. Development and history are deleted from the database at once.
- **DAM-3.** The tree shows folders as they are on disk, with the number of photographs.
- **DAM-4.** Indexing runs in the background; photographs already read can be used immediately.
- **DAM-5.** Changes in library folders are detected in real time, with a check at startup. Photographs on a disconnected disk stay in the tree, marked as unavailable.
- **DAM-6.** An unreadable file appears with a warning and its cause, and does not stop indexing.
- **DAM-25.** The library stays fluid up to 100,000 photographs, on internal and external disks. Network disks are not part of the tests.
- **DAM-26.** A missing file or a disconnected disk never deletes development or history.

### Viewing

- **DAM-7.** The grid shows the chosen folder only; a switch includes subfolders and keeps its state. Order is by capture date or name.
- **DAM-8.** The single view fits the window or shows 100%, and moves to the previous and next photograph.
- **DAM-9.** An undeveloped RAW first shows the camera preview, then Tank's rendering. Rendering runs in the background for open folders, visible photographs first, and pauses while the user works in Develop.
- **DAM-12.** The RAW and JPEG of one shot are one photograph with two files, moved, renamed and deleted together. They are recognized by equal folder and name.
- **DAM-24.** JPEG and TIFF files can be viewed and managed, but not opened in Develop.

### Operations on files and folders

- **DAM-10.** One or more photographs are moved by dragging them onto the tree or with a command.
- **DAM-11.** One or more photographs are renamed together with a name template made of text and variables. The extension cannot be changed.
- **DAM-13.** The XMP always follows the photograph. After a move or rename, library entry and development stay linked.
- **DAM-14.** If moving or deleting several photographs fails in part, Tank lists the files changed and those left as they were.
- **DAM-15.** Moves and renames can be undone even after Tank is closed. If files have changed meanwhile, Tank explains why it cannot undo. The last 100 operations are kept.
- **DAM-21.** Deletion is separate from removal from the library. It asks for confirmation, lists the files involved and moves them to the system trash with their XMP.
- **DAM-22.** Tank never deletes permanently. If a disk has no usable trash, deletion does not happen and Tank explains why.
- **DAM-23.** A photograph restored from the trash recovers the version saved in its XMP, not its history.
- **DAM-27.** Folders are created, renamed, moved and deleted from the tree. A folder goes to the trash whole, after a summary of photographs, subfolders and other files.
- **DAM-28.** Before removing or deleting, Tank warns about changes not saved to the XMP and offers to save them.

### Batch rename

- **DAM-29. Variables.** Inserted from a menu or typed in the syntax of darktable and Ansel, for example `$(EXIF.YEAR)$(EXIF.MONTH)$(EXIF.DAY)_$(SEQUENCE[4,1])`. Available: current name, folder, sequence number with chosen digits and start, capture date and time, camera, lens, ISO, aperture, shutter speed, focal length, free text. The darktable transformations also work: default value, substring, replacement, upper and lower case. Templates can be saved by name.
- **DAM-30. Preview.** Before confirming, the user sees every old and new name. Duplicate, taken or overlong names, invalid characters and variables without a value are flagged. Renaming starts only when every case is resolved by skipping the photograph or adding a number.
- **DAM-31. File protection.** Renaming never overwrites or deletes anything, even if a file with the same name appears after the preview: the check is part of the rename itself. RAW, paired JPEG and XMP are renamed together. Each step is recorded before it runs; after an error, a crash or a disconnected disk, Tank completes the batch or restores every starting name. Swaps and changes of letter case go through a temporary name. Tests include forced interruptions and external exFAT and NTFS disks.
- **DAM-32. Restore.** One command undoes a whole batch and restores photographs, JPEG, XMP and database to the previous names, even after Tank is closed. If an old name has been taken meanwhile, Tank reports it and does not replace the file.
- **DAM-33. Original name.** The database keeps the first name of every photograph, and the XMP receives it on saving. It can be restored beyond the last 100 operations.

### Metadata

- **DAM-16.** The information panel shows date, camera, lens, focal length, shutter speed, aperture, ISO, dimensions and position. A button opens the full list. EXIF data is read-only.
- **DAM-17.** New XMP files are named `photo.orf.xmp`. Tank also reads existing `photo.xmp` files.
- **DAM-18.** Writing keeps every field Tank does not know. If the XMP already belongs to darktable or Ansel, Tank uses the same file with its own fields. Developments made in the other program are not converted.
- **DAM-19.** In the MVP Tank writes only the development and the original name (DAM-33) to the XMP. Existing ratings and tags are kept for later modules.
- **DAM-20.** Coexistence with darktable and Ansel is tested in both directions before M2 closes. Ansel's code keeps fields it does not know; this has not been tested on real files.

## Develop workspace

### Rendering goal

- **DEV-35. Detail and materiality.** Development maximizes the ratio of detail to noise and gives the photograph the strongest possible sense of material: legible surfaces and textures, without halos, artificial patterns or smeared areas. In the MVP this rests on demosaicing alone, chosen and tuned for this goal.
- **DEV-36. Later modules for detail.** Starting point: recovery of capture sharpness on linear data, reduction of colour noise only and, for comparison, sharpening of the L channel in Lab.

### Saving and history

- **DEV-1.** A RAW opens from the DAM; going back restores the same folder and selection.
- **DEV-2.** The preview updates while a control moves, fitted to the window or at 100%.
- **DEV-3.** Every adjustment can be undone, redone and reset.
- **DEV-4.** Every change is saved to the database at once, with permanent history. The XMP is updated only when the user saves. Each photograph has one development.
- **DEV-11.** A development records the version of its algorithms. Updating Tank does not change a developed photograph without consent.
- **DEV-22.** One complete slider movement is one history step. Going back and editing adds a new step and deletes none.
- **DEV-23.** Saving to XMP applies to the open photograph or to all those selected in the grid.

### Adjustments

| Code | Function | On opening | Controls |
| --- | --- | --- | --- |
| DEV-5 | Demosaicing | AMaZE in detail, VNG4 in flat areas; threshold from the noise of the file | None |
| DEV-6 | White balance | As shot | Temperature, tint, picker, presets, automatic, reset |
| DEV-7 | Exposure | 0 EV, with a fixed calibration per camera model | Slider in EV, automatic, reset |
| DEV-9 | Colour profile | Default DCP for the camera, otherwise Rawler's matrices | Choice of DCP, switches for LookTable and curve |
| DEV-8 | Tone mapper | Adapted to the photograph | Contrast, highlights, shadows, colour in highlights; under Advanced: white point, black point, reference grey; adapt again |

- **DEV-24. Exposure reset.** Returns to 0 EV and respects the compensation set in camera.
- **DEV-25. Automatic exposure.** Runs only on request, by at most 2 EV. It starts from the log-average luminance between the 10th and 90th percentiles, preserves night scenes and does not darken backlit subjects.
- **DEV-26. Tone mapper adaptation.** Computed at first opening from the 0.5 and 99.5 percentiles of luminance, then only on request. Changing exposure does not recompute it.
- **DEV-27. Clipped highlights.** Light colour reconstruction is always on. Where every channel is saturated, detail does not come back.
- **DEV-28. White presets.** Daylight 5500 K, cloudy 6500 K, shade 7500 K, tungsten 2850 K, fluorescent 3800 K with tint +20.
- **DEV-29. Ranges.** Exposure −5 to +5 EV, temperature 2000 to 25000 K. Other sliders go from −100 to +100 and start at 0.
- **DEV-37. White balance computation.** Controls are the same with or without a DCP; the computation may differ. With a DCP, follow the DNG specification, for which the profile was built. Without one, use Rawler's matrices with the chromatic adaptation chosen in M0. If CAT16 brings no visible advantage, keep one method for both.
- **DEV-38. Changing profile.** A grey set with the picker, or neutral as shot, stays neutral when a DCP is enabled or changed. A white set by temperature and tint keeps those values, and the rendering may change slightly.

### Colour and formats

- **DEV-10.** The MVP opens every format listed in the scope.
- **DEV-14.** Rawler's matrices are the starting point. A DCP from the user, Cobalt included, replaces them. The default DCP of a camera model applies to new photographs and can be changed on each one; developed photographs do not change.
- **DEV-15.** The LookTable of the DCP is applied and can be switched off. The curve is ignored; if enabled it replaces the tone mapper and disables its sliders, while exposure stays available.
- **DEV-16.** RAW files are read with FlashRaw; Rawler is the backup. X3F has no backup.
- **DEV-17.** Files already demosaiced, such as ProRAW, skip demosaicing. Apple's local tone map is ignored.
- **DEV-18.** Monochrome RAW files skip demosaicing, white balance and colour profile. The matching controls do not appear.
- **DEV-19.** X3F files follow a dedicated colour path, for Merrill and Quattro sensors.
- **DEV-20.** An X3F can also be developed as monochrome: a ready mix of the three layers, with three separate sliders for the weights.
- **DEV-30.** If Tank has no colour data for a camera, it uses the matrices in the file. If those are missing too, it uses approximate colour, warns the user and suggests importing a DCP.
- **DEV-21.** The tone mapper is calibrated on the display. Adaptation to paper comes with soft proofing.

### Display and export

- **DEV-12.** The image uses the ICC profile the system sets for that monitor. The user can choose another; if none exists, Tank warns.
- **DEV-13.** Export writes a 16-bit TIFF at original size, in ProPhoto RGB or another chosen profile, with all metadata, GPS position included.
- **DEV-31.** The user chooses the folder and Tank offers it again next time. The file takes the name of the RAW, with a number if it exists.
- **DEV-32.** One or more photographs are exported together in the background, with progress and cancel. An interrupted export leaves no partial file.
- **DEV-33.** TIFF files are always computed on the CPU. Previews use the GPU, with no visible difference.
- **DEV-34.** The TIFF is uncompressed and the conversion uses the relative colorimetric intent.

## Interface

- **UI-1. Panels.** One per side, collapsible. DAM: folders on the left, information on the right. Develop: adjustments on the right. One key hides them all.
- **UI-2. Greys.** `#777777` around the photograph and `#2E2E2E` for panels, both neutral. They go through the monitor profile and do not change with selection or pointer. To be tried on Paolo's monitor. Paolo changed the panels from `#686868` on 2027-01-02, choosing proposal A of the [design system](../design-system.md).
- **UI-3. White border.** Shown around the photograph in Develop on request, with one key.
- **UI-4. Shortcuts.** Single letters are always active, except while typing in a text field, together with standard combinations such as Ctrl+Z and Ctrl+S.
- **UI-5. Keys.** G grid, E single view, D Develop, Z 100% or fitted, B white border, H hide panels, F2 rename, Delete removes from the library, Shift+Delete moves to the trash. Both always ask for confirmation.
- **UI-6. Languages.** Italian and English, following the system language.
- **UI-7. Accessibility.** Every function works from the keyboard and every control has a name that screen readers can read, with any toolkit.
- **UI-8. Guidelines.** The GNOME HIG is binding only if libadwaita is chosen.

## Modules and MCP server

- **MOD-1.** Each module declares name, version, dependencies, commands and exposed data. Interface and MCP use the same commands.
- **MOD-2.** Develop, export and the MCP server can be disabled. Library, file reading, database and base colour are always active.
- **MOD-3.** A disabled module disappears from interface and MCP. Its data is kept.
- **MCP-1.** The server is off until the user enables it, and is reachable only from the local computer.
- **MCP-2.** Access starts read-only. With the user's permission the assistant changes developments, which can always be undone.
- **MCP-3.** Read access covers folders, EXIF and adjustments, with units and ranges. Previews and GPS position each need a separate permission, because they may leave the computer.
- **MCP-4.** File operations, removals from the library and exports always need confirmation in Tank.
- **MCP-5.** Every action of an assistant appears in a log.
- **MCP-6.** Text read from photographs reaches the model as data, never as instructions.

## Performance and installation

- **PRE-1. Reference computer.** Laptop with Intel i7-11850H, 32 GB of RAM, SSD and Nvidia RTX A4000 with 8 GB, running a customized Fedora Silverblue.
- **PRE-2. Develop.** Sliders update the preview in 16 ms and a 20 MP RAW is ready in 1 second. These are targets, to be verified with the first prototype.
- **PRE-3. GPU.** Part of the MVP from the start, for previews. Every algorithm is validated on the CPU first. Without a usable GPU, Tank works on the CPU, more slowly.
- **PRE-4. Difference between GPU and CPU.** Initial threshold: mean ΔE2000 up to 0.1, maximum up to 0.5.
- **PRE-5. Installation.** Flatpak. Trash, external disks, GPU and monitor profile are tested inside the sandbox from M0.

## Milestones and tests

| Milestone | Content |
| --- | --- |
| M0 | Colour, tone and toolkit trial screens |
| M1 | Development engine on the CPU |
| M2 | DAM workspace |
| M3 | Develop workspace with GPU previews |
| M4 | Integration, package and MVP |

- **TEST-1. Photographs.** Paolo's stay private and outside the repository. Public samples with a free licence cover missing formats and automated tests.
- **TEST-2. Judgement.** Made on Paolo's calibrated external monitor.
- **TEST-3. X3F colour.** The reference is SIGMA Photo Pro in neutral style, on TIFF files exported by Paolo. Colour is checked, not tone.
- **TEST-4. Successful MVP.** On 20 photographs of different subjects, compared blind, at least 15 are equal to or better than Paolo's current developments in darktable, Ansel or RawTherapee. Paolo also takes a real job from library to TIFF with Tank alone, without blocking defects or damage to files.
- **TEST-5. Fair comparison.** For TEST-4, current developments are exported without sharpening or noise reduction, which Tank does not have in the MVP.

## Decided by experiment

Each entry starts from a hypothesis, not a decision, and closes with a test within its milestone.

| Question | Starting hypothesis | How it is decided | By |
| --- | --- | --- | --- |
| Tone renderer | A, asymmetric sigmoid | Paolo chooses between A and B on images; only the winner enters the MVP | M0 |
| Working space | Linear Rec.2020 | Hue errors and negative values compared with ACEScg | M0 |
| Curve axis | Luminance Y | Comparison with L\* on the same images | M0 |
| Cobalt colour and tone curve | Separable | LookTable measured with and without the curve | M0 |
| Chromatic adaptation without a DCP | CAT16 | Comparison with the DNG method and plain sensor multipliers in daylight, tungsten and LED light | M0 |
| Toolkit | None | The same screen in craft-ui, libcosmic and libadwaita: Paolo judges the look, measurements cover speed, colour and greys | M0 |
| Exposure calibration | To be measured | Comparison with E-M1 Mark III JPEG files | M1 |
| Demosaicing | AMaZE+VNG4 | Confirmed against RCD+VNG4 on Paolo's RAW files | M1 |
| Automatic white balance | Gray Index | Comparison with Grey Edge on Paolo's RAW files | M1 |
| Monochrome mix for X3F | Minimum-noise weights | Noise measured on Merrill and Quattro files | M1 |
| Grid fluidity | 100,000 photographs | Thresholds in milliseconds, set on the reference computer | Start of M2 |
