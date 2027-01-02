# Tank

Tank is an open-source RAW photo manager and developer for Linux. It is built
around a scene-referred engine, with natural colour, film-inspired tonal
rendering and fine-art printing as its priorities.

> **Status: specification approved.** The [MVP specification](docs/specs/mvp.md)
> is complete. There is no application code yet, and nothing to install.

## Goals

- Keep image data tied to the light of the scene until the final rendering
  step, without clipping it early.
- Keep colour processing separate from tonal rendering.
- Aim for soft highlights, deep but readable shadows, rich midtones and
  controlled saturation.
- Treat the print as a first-class result, with ICC colour management and soft
  proofing. The tone mapper is calibrated on the display first; a later
  soft-proofing module adapts the image to the paper.

## Core principles

1. **Modular.** Apart from a few fundamental functions, Tank is made of
   independent workspaces and modules. Users can disable the modules they do not
   need.
2. **LLM native.** An MCP server gives access to every enabled module, and each
   module produces output that a language model can understand.
3. **Secure.** Photographs are protected from application bugs and from
   image-based attacks.
4. **Fast.** Processing is GPU accelerated and the code is optimised.
5. **Beautiful to look at and to use.** The interface follows the best
   practices of photographic software and is pleasing as well as practical.

## Workspaces

Each workspace is built around one workflow, with its own modules and layout.

| Workspace | Purpose | In the MVP |
| --- | --- | --- |
| DAM | View and manage the whole picture library | Core features only |
| Develop | Develop a single image | Core features only |
| Map | See where geotagged pictures were taken | No |
| Print | Print a single image | No |
| Tethering | Shoot with the camera connected to the computer | No |

Development proceeds in incremental milestones, with a testing phase between one
milestone and the next. The MVP covers only the core features of the DAM and
Develop workspaces.

## Technology

| Area | Choice | Status |
| --- | --- | --- |
| Language | Rust | Decided |
| GPU acceleration | Vulkan Compute | Decided |
| ICC colour management | LittleCMS 2 | Initial reference |
| User interface | craft-ui, libcosmic, libadwaita | To prototype and compare |
| RAW decoding | FlashRaw, with Rawler as the backup | Decided |
| Packaging | Flatpak | Decided |
| Camera colour | Rawler's matrices, replaceable with the user's DCP profiles | Decided |
| Working colour space | Rec.2020, ACEScg | Under evaluation |
| Tone mapping | Asymmetric sigmoid, perceptual (JMh) | Two alternatives to prototype and compare |

The initial RAW formats are ORF, DNG (Apple ProRAW included) and ARW. The MVP
also supports Sigma X3F (Foveon) and monochrome RAW files, and can develop an
X3F as monochrome. The reference camera
is the Olympus E-M1 Mark III.

## License

Copyright (C) 2027 the Tank contributors.

Tank is free software: you can redistribute it and/or modify it under the terms
of the GNU General Public License as published by the Free Software Foundation,
either version 3 of the License, or (at your option) any later version. It is
distributed without any warranty. See [LICENSE](LICENSE) for the full text.

SPDX-License-Identifier: `GPL-3.0-or-later`
