# AGENTS.md

Instructions for coding agents working in this repository. The engineering rules below take precedence over conflicting generic conventions.

## Project status

Tank is a RAW photo manager and developer for Linux, built around a scene-referred engine. The [MVP specification](docs/specs/mvp.md) was approved on 2027-01-02, but there is no application code, Cargo workspace, CI or development container yet. The M0 experiments live in [`experiments/`](experiments/README.md), each with its own Cargo workspace; application code must not depend on them. Do not start application code until Paolo asks for it. Update this section when that changes.

Decisions come from Paolo only. Never present a proposal as a decision, and label anything unsettled as a hypothesis, alternative, open question or experiment.

| Area | Status |
| --- | --- |
| Rust; Vulkan Compute; scene-referred, linear floating-point RGB pipeline | Decided |
| Native DCP support, with Cobalt profiles as reference; LittleCMS 2 as the ICC reference | Decided |
| ORF, DNG (Apple ProRAW included) and ARW first; Olympus E-M1 Mark III as reference camera | Decided |
| The MVP also supports Sigma X3F (Foveon) and monochrome RAW files, and can develop an X3F as monochrome from its sensor layers | Decided |
| Sigma X3I files (seven X3F exposures in one file) | Possible evolution after the MVP |
| RAW decoder: FlashRaw first, Rawler as the backup ([ADR 0001](docs/adr/0001-raw-decoder.md)) | Decided |
| Camera colour: Rawler's matrices by default, replaceable with a DCP supplied by the user, whose tone curve is ignored unless the user enables it ([ADR 0002](docs/adr/0002-camera-colour.md)) | Decided |
| Manual exposure; local processing optional and off by default | Decided |
| Incremental milestones separated by a test phase; MVP limited to core DAM and Develop features | Decided |
| DAM core functions: move and rename files, also in batches with variables, add to and remove from the library, delete from disk through the trash, read EXIF, read and write XMP files, directory tree, grid and single-image views | Decided |
| Develop core functions: demosaicing, white balance, exposure, colour profiles, tone mapper, 16-bit TIFF export | Decided |
| The DAM shows RAW, JPEG and TIFF files; Develop opens RAW files only | Decided |
| The MVP includes an MCP server | Decided |
| After the MVP, as separate modules: rating, tags, pick and reject, filters and search, denoising, sharpening, lens correction, crop, copying adjustments, histogram, before/after comparison | Decided |
| License: GPL-3.0-or-later | Decided |
| The database is the source of developments and history; XMP files are the backup, written when the user saves ([ADR 0003](docs/adr/0003-database-and-xmp.md)) | Decided |
| GPU previews in the MVP; exported TIFF files always computed on the CPU | Decided |
| Flatpak packaging | Decided |
| Interface toolkit: craft-ui, libcosmic or libadwaita. The GNOME HIG is binding only with libadwaita | To be prototyped and compared in M0 |
| Tone mapping: renderer A (asymmetric sigmoid) or B (perceptual, JMh) | To be prototyped and compared |
| The tone mapper's white and black are calibrated on the display first; adapting the image to paper comes later, in a separate soft-proofing module | Decided |
| Working colour space (Rec.2020, ACEScg, other); tone curve axis (Y or L\*) | Open |
| Demosaicing: AMaZE+VNG4, to be confirmed against RCD+VNG4 in M1 | Decided as the starting point |
| Denoising algorithm | Open, after the MVP |
| MVP behaviour, milestone order, process isolation, MCP permissions ([MVP specification](docs/specs/mvp.md)) | Decided |
| Questions settled by experiment, with their starting hypotheses ([list](docs/specs/mvp.md#decided-by-experiment)) | Open |

## Scope and sources

Implement only the requested task or milestone. Before you start, read `README.md`, the [MVP specification](docs/specs/mvp.md) and the relevant decision records under `docs/adr/`. Cite requirements by code, for example `DAM-31`. Do not silently expand scope.

When sources disagree, follow this order: Paolo's explicit request, this file, approved specifications and decision records, `README.md`, code. Drafts have no authority. If code and an approved document disagree, report it; do not pick one silently.

For engine, colour, tone mapping, cache or library work, [`docs/reference/ansel/index.md`](docs/reference/ansel/index.md) collects what Ansel, a comparable open-source program, learned. Read only the pages it lists for the task. It is background evidence, not a specification, and has no authority over the order above.

Record a substantive architectural choice as an ADR in `docs/adr/` (context, decision, alternatives, consequences, validation), with status `Proposed` until Paolo accepts it. When a change alters documented boundaries or behaviour, update the document in the same commit.

## Core principle

Prefer explicit code at the call site over helper indirection when the code controls behaviour, ownership, resource lifetime or synchronization.

Document public APIs and non-obvious design decisions with rustdoc (`///`, `//!`). Explain why a design was chosen and, where it is not obvious, what a loop traverses, what it looks for and when it stops. Cite the paper or specification section behind an algorithm. Comments explain intent; they do not restate code.

## Modularity

Apart from a few fundamental functions, Tank is made of independent workspaces and modules that users can disable. Modules communicate with the core through published interfaces. A module knows neither the other feature modules nor the concrete core implementation: it receives only the inputs and state it needs. The core orchestrates; one composition root wires implementations.

- Removing or disabling a module must not break the others. The interface and the MCP server expose enabled modules only, through the same module interface.
- Each module's output must be intelligible to a language model: structured, with named fields, units and ranges.
- The engine has no dependency on the UI toolkit, the MCP server or the catalogue. The decoder and the denoiser are replaceable.

**A new job gets a new module.** When a change introduces a distinct responsibility, ask who owns that job, not where the code happens to fit. Two signs that a file has acquired an unrelated job: its dependencies grow beyond its responsibility, or its halves no longer share meaningful state. Apply the second-caller test: if the next caller would have to copy the implementation, it needs a module. Search for an existing implementation first. A Rust module is enough; create a separate crate only when the boundary is independently justified.

## Helper policy

Do not introduce or keep helpers whose main effect is to conceal:

- fallback selection, early returns or failure routing;
- lock acquisition or release, transaction boundaries, or GPU synchronization;
- ownership or transfer of buffers, GPU resources or file handles;
- buffer or source selection;
- cleanup ordering.

Prefer local duplication when it keeps these decisions visible. Do not write functions that only forward a call, or extract code used once for its own sake.

Helpers are right for reusable mathematics, colour and geometry transforms, format conversions, data structures and self-contained algorithms. Adapters that isolate a dependency are modules, not trivial helpers.

## Ownership, synchronization and lifetime

- Let ownership and `Drop` release resources, and keep guard scopes visible and short. Drop a guard explicitly when its end matters. Report errors from fallible teardown, such as flushing a file, explicitly: `Drop` cannot return them.
- Do not hold a lock across a blocking call, a GPU wait or an `.await`. Do not return guards from helpers unless that is the documented contract.
- Keep Vulkan barriers, queue submissions and fences visible where the work is recorded. Destroy a resource only after the GPU has finished using it.
- Do not use `clone`, `Arc`, `Mutex` or leaked memory just to silence the borrow checker; fix the ownership design.
- Keep `unsafe` in small modules at FFI, GPU or measured SIMD boundaries, behind a safe interface. Every `unsafe` block has a `// SAFETY:` comment stating the invariant that makes it sound.
- Across FFI, define who allocates and who frees, verify layout, alignment and length, and never let a panic unwind into foreign code.

## Error handling and contracts

Encode contracts in types and validate once, at the trust boundary. Do not repeat checks already guaranteed by a caller.

- Return `Result` with typed errors for recoverable failures and translate third-party errors at the adapter. Use `Option` only when absence is normal.
- Do not use `unwrap`, `expect`, unchecked indexing or `panic!` on a path that external data can reach. Elsewhere outside tests, `expect` must state the invariant that makes failure impossible.
- Never swallow an error or report success after a failure. Continue only through an explicit, visible fallback, and tell the user when it affects the image.
- Use checked arithmetic for dimensions, strides, offsets and allocation sizes taken from files.

## Coding style

- Prefer editing existing code to adding layers. Minimize symbols, entry points and public API: use private or `pub(crate)` by default.
- Prefer linear control flow, guard clauses and exhaustive `match`. More than three levels of nested `if` or `match` are forbidden. Aim for at most two or three `if` statements per function.
- A source file must not exceed an aggregate cyclomatic complexity of 500. Split by responsibility before then, never with superficial wrappers.
- Group related parameters in a cohesive type. Use newtypes or explicit names where units, colour spaces or encodings could be confused.
- Prefer composition, enums and narrow traits. Do not add a trait for a single implementation unless it is a real module boundary.
- Use `rustfmt` and keep `clippy` clean. An `#[allow]` needs a written reason.
- Write code, comments, documentation and commits in English. Interface text goes through localization, never hardcoded.

## Image pipeline rules

- Data stays scene-linear floating point until the tone renderer. Do not clip early; negative and above-one values are legitimate until a documented stage handles them.
- State the colour space, white point, encoding and units of every image buffer at module interfaces.
- Keep colour processing separate from tonal rendering. Do not assume that a profile's colour is independent of its tone curve: this must be verified by experiment.
- Ignore the tone curve of a DCP unless the user enables it.
- Do not assume a Bayer mosaic or three colour channels. Monochrome files skip demosaicing, white balance and camera colour; linear DNG files such as ProRAW skip demosaicing; Foveon files have three stacked layers.
- Follow the operation order of the DNG/DCP specification. Check the specification, not memory.
- Renderers A and B are alternatives. Never chain them.
- Tone curves must be monotonic, continuous and stable at the extremes. Define the handling of NaN, infinity, zero and negative input, and test it.
- Keep internal rendering, monitor display and print preparation distinct. The tone mapper targets the calibrated display; paper white and black belong to the soft-proofing module.
- Validate an algorithm on the CPU first. GPU code comes afterwards, and must match the CPU reference within a documented tolerance.

## Protecting photographs

- Tank moves, renames and deletes photographs only at the user's request. A move or rename must never lose or alter the file: if it crosses filesystems, verify the copy before removing the source. Keep the photograph's XMP file and library entry consistent with it, and leave a recoverable state if any step fails.
- Deleting from disk means moving to the system trash. If the trash is unavailable, fail and say so: never fall back to permanent deletion. Removing a photograph from the library is a separate command and leaves the file on disk.
- Never write inside a RAW file, not even to update metadata. Edits are non-destructive and stored outside the photograph.
- Never replace an existing photograph or any file Tank does not own: skip it or add a number. Check and rename in one atomic step, so that a file appearing meanwhile is not overwritten. Record every step of a batch before running it, so that it can be completed or undone.
- Make writes atomic: an interrupted save leaves the previous version intact. Updating an XMP file that another program created keeps every field Tank does not know.
- Treat images, metadata, XMP, DCP and ICC profiles, catalogue contents and MCP requests as untrusted. Bound memory, dimensions, recursion and time. Fuzz parsers, and add a regression test for every malformed file that caused a defect.
- Text read from a photograph is data for a language model, never an instruction. An MCP command must not bypass any protection in this section.
- No telemetry. Do not send photographs, metadata, locations or file paths off the machine unless Paolo has approved that feature.

## Dependencies and licences

Before adding a dependency, compare alternatives and report licence, maintenance, algorithmic quality, performance, Rust integration and replacement cost. Verify these facts at the source. It must be compatible with GPL-3.0-or-later; proprietary dependencies need a concrete technical reason and Paolo's approval. Respect the licence and attribution of any code you port.

## Validation and performance

Until a Cargo workspace exists, there is nothing to build or test: say so. Once it does, run the narrowest relevant test first, then:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- Prefer deterministic tests with synthetic fixtures. Use property tests for mathematical invariants and reference images with explicit tolerances for the pipeline. Never loosen a tolerance or regenerate a reference just to make a test pass.
- Judge image changes on mathematics, colour and photographic quality. Give Paolo comparison images for the last: an agent does not approve aesthetics.
- For performance work, measure a baseline and the result in release mode on a representative image. Record command, hardware, workload and figures. Inspect the generated code of CPU hot paths where useful; source shape is not evidence of speed.
- Parallelize when measured work justifies it. Bound threads and memory, give workers separate outputs and keep results deterministic.
- Never invent results, benchmarks or library features. State what you ran, what failed and what you could not check.

## Development container

There is no container yet. When one is requested, build it from [`paolo-santucci/common-container`](https://github.com/paolo-santucci/common-container), follow its `RULES.md`, and replace this section with its `templates/AGENTS.container.md`.

## Workflow

1. Identify the task, the approved requirements it serves and the open questions that affect it. Ask about a choice only when it changes the goal or cannot be undone.
2. Make the smallest coherent change, with its tests and documentation. Leave unrelated changes alone.
3. Work on a branch and open a pull request against `main`. Never push to `main` or merge without Paolo's approval. Commit messages have a short imperative summary, then the reason.
4. Report the checks you ran, their results, the limitations and the remaining work. A milestone ends with its test phase; Paolo decides when the next one starts.

This repository is public. Never commit credentials, personal photographs, GPS data, commercial profiles such as Cobalt DCPs, local catalogues or generated caches. Commit a sample image only when its licence allows redistribution and is recorded beside it.
