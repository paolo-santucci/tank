# Colour laboratory

Command-line program for the colour and tone questions of milestone M0
([list](../../docs/specs/mvp.md#decided-by-experiment)). It produces evidence,
not decisions, and no code here is part of the application.

- What the experiments found: [results/FINDINGS.md](results/FINDINGS.md)
- Every number: [results/measurements.md](results/measurements.md) and
  [results/public-profiles.md](results/public-profiles.md)

## Use

```sh
cargo run --release -- report                       # all measurements, under a second
cargo run --release -- chart out/chart              # synthetic exposure sweeps
cargo run --release -- profiles private/*.dcp       # LookTable and curve of DCP files
cargo run --release -- develop photo.orf out/photo --ev 1.0
cargo run --release -- develop photo.orf out/cobalt --dcp private/standard.dcp
```

Options of `develop`: `--ev auto` applies a simplified DEV-25; `--match` exposes every
candidate to the same mean L\* as A, needed for a fair look; `--fade`, `--saturation`
and `--hue-shift` set the colour of A and B; `--white` replaces the
automatic white point; `--bleach` and `--preservation` set the variant and the "color
preservation" of filmic v8; `--landing` softens the arrival at white and
`--toe` deepens the shadows of the curve that A, B and the per-channel reference share; `--no-look` leaves out the LookTable; `--size` sets the longest
side. With `--dcp` it also renders the curve of the profile and measures A and B against it.

`develop` writes one PNG per candidate. It adapts black and white to the
photograph (DEV-26) and makes one pixel from each 2x2 Bayer cell, so the image has
half the width and height. Demosaicing is a question for M1. Without a DCP it uses
CAT16 and adds `a-dng-adaptation.png` for comparison. The E-M1 Mark III uses
Rawler's two matrices; other cameras use the preferred matrix in the file.

Put photographs and commercial profiles in `private/`. Git ignores `private/` and `out/`.

`tools/bake_aces2.py` creates the ACES 2.0 reference in `out/`. Without it, the
program says so and leaves ACES 2.0 out. `tools/contact_sheet.py` puts several
renderings on one neutral grey sheet.

## Checks

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Sources

| Item | Source and licence |
| --- | --- |
| `data/*.csv` | [colour-science](https://github.com/colour-science/colour) 0.4.7, BSD-3-Clause, exported by `tools/export_reference_data.py` ([notice](data/NOTICE)) |
| E-M1 Mark III matrices | Rawler 0.9.0, LGPL-2.1-only, see [ADR 0002](../../docs/adr/0002-camera-colour.md) |
| AgX constants | Filament by way of three.js 0.188, MIT |
| Filmic v8 (`src/filmic.rs`) | Port of `src/iop/filmicrgb.c` of [Ansel](https://github.com/aurelienpierreeng/ansel), commit 61098f4, GPL-3.0-or-later. `data/filmic-v8.csv` is the output of the original C functions, compiled outside Ansel, on 450 random colours in 18 settings |
| ACES 2.0 | OpenColorIO 2.6, BSD-3-Clause, run from Python and not linked |
| `flashraw` 0.7.3 | MIT or Apache-2.0, decided in [ADR 0001](../../docs/adr/0001-raw-decoder.md) |
| `png` 0.18 | MIT or Apache-2.0. Chosen over `image`, which carries many formats that are not needed here |
