# Log

Append new entries at the end. Format: `## [date] operation | subject`. Operations: `ingest`, `query`, `lint`, `decision`.

## [2027-01-02] ingest | First version from Ansel's documentation

- Requested by Paolo: download Ansel's documentation and add it to the project as an LLM wiki.
- Sources: developer notes, user manual and website, read from the commits listed in [sources](sources.md).
- Choice made by the agent: summarise what is useful to Tank and list everything else in the [catalogue](catalogue.md), instead of copying the documents. Reasons: the website may not be copied, and the originals are long and partly out of date.
- Read in full or in large part: notes on colour, profiles, filmic and AgX, highlights, filter array, image types, interpolation, resizing, OpenCL accuracy, Exiv2, XMP scan, thumbnails, removal, export, static modules; manual pages on colour management, tone mapping, white balance, demosaicing, highlights, sidecars, import, storage, processing, export and proofing; articles on scene-referred work, printing, colour on Linux and colour controls.
- Read in part: pipeline cache, history, mipmap cache, architecture rules, neural denoising, module notes; articles on the pipeline and lighttable rewrites; white-balance article.

## [2027-01-02] lint | Known gaps

- The API reference on `dev.ansel.photos` and Ansel's source code were not read.
- Notes on masks, drawing, GTK, selection, tethering, telemetry and packaging are only listed in the catalogue.
- No finding was reproduced. WB-4 (Olympus white balance) and HL-4 (clipping level) are the first worth testing on E-M1 Mark III files.
- A search for "DCP" in the developer notes and the topic pages of the manual found no description of how DCP profiles are applied. Use the DNG specification for that.

## [2027-01-02] decision | Aligned with the approved MVP specification

- Updated the notes about Tank on demosaicing, white balance, print and XMP files to match the specification and ADR 0002 and 0003, approved the same day.
