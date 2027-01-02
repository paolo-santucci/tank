# Ansel reference wiki

What [Ansel](https://ansel.photos)'s documentation teaches that is useful to Tank. Ansel is a scene-referred RAW developer and photo manager for the desktop, derived from darktable and released under GPLv3. It has already met many of the problems Tank will meet.

**This wiki describes another program. It does not decide anything for Tank.** Specifications approved by Paolo and accepted ADRs win over any page here. Only lines labelled `inference` speak about Tank, and they are suggestions to test.

## How to use it

1. Find your task in the table and read only the pages it names.
2. Cite findings by ID, for example `TONE-4`, and check their label before relying on them.
3. Open the linked source before you build on a detail: the pages are summaries.
4. If no page answers, search the [catalogue](catalogue.md), which lists every document by title. It is long: search it, do not read it through.

| Task | Read |
| --- | --- |
| Working space, order of operations, where a module belongs | [scene-referred-pipeline](scene-referred-pipeline.md) |
| RAW decoder, levels, DNG matrices, metadata | [raw-input](raw-input.md) |
| Demosaicing, clipped highlights | [demosaic-and-highlights](demosaic-and-highlights.md) |
| White balance, chromatic adaptation, camera profiles | [white-balance-and-camera-colour](white-balance-and-camera-colour.md) |
| Renderers A and B, curves, hue and chroma, gamut | [tone-mapping](tone-mapping.md) |
| LittleCMS, monitor profiles, Wayland | [icc-and-display](icc-and-display.md) |
| Print, soft proof, black point | [print-and-proofing](print-and-proofing.md) |
| Regions, resampling, tiles | [geometry-and-tiling](geometry-and-tiling.md) |
| Caching of intermediate results, previews, export | [pipeline-cache](pipeline-cache.md) |
| Edit history, locking, saving, copying edits | [history-and-concurrency](history-and-concurrency.md) |
| Shader precision, GPU and system memory | [gpu-and-memory](gpu-and-memory.md) |
| Catalogue, XMP, folder scans, import, removal | [library-and-sidecars](library-and-sidecars.md) |
| Image grid, previews | [thumbnails](thumbnails.md) |
| Denoising, lens correction, scopes, local tone (after the MVP) | [later-modules](later-modules.md) |
| Any other subject covered by Ansel | [catalogue](catalogue.md) |
| Versions read, licences, reliability | [sources](sources.md) |
| History of this wiki | [log](log.md) |

## Evidence labels

| Label | Meaning | Weight |
| --- | --- | --- |
| `audited` | Developer note in the group Ansel checked claim by claim against its code | Strong for Ansel's behaviour |
| `dev-note` | Any other developer note | Good; check the code if it matters |
| `manual` | User manual | Fair; parts are out of date |
| `author` | Article or opinion of Ansel's main developer | A reasoned position, not proof |
| `measured` | The source reports a measurement | Strong for the hardware and files used; not repeated for Tank |
| `inference` | Our reasoning about Tank | Weakest: test it |

No label means that a choice is right for Tank. A well documented decision can still depend on OpenCL, GTK 3 or darktable's old code.

## Maintaining the wiki

The structure follows the [LLM wiki pattern](sources.md#karpathy-llm-wiki): the sources stay untouched and agents maintain these pages.

- **Paraphrase.** Do not copy passages or images. Ansel's website is copyrighted; see [sources](sources.md#licences).
- **Update:** pull the clones, compare with the commits in [sources](sources.md), read what changed, correct the pages, change the commits there and in the links, then add a line to the [log](log.md).
- **Add a finding:** give it the next free ID on its page, a label and a link to the source at the commit read. Never reuse an ID; mark a withdrawn finding as withdrawn.
- **Separate** what Ansel does from what Tank might do. The second belongs under "What it means for Tank" with the label `inference`.
- Keep one subject per page and aim for under 900 words.
- When an experiment of Tank confirms or contradicts a finding, link the result here.
