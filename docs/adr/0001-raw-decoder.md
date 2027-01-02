# 0001. FlashRaw as the RAW decoder, Rawler as the backup

- Status: Accepted by Paolo, 2027-01-01
- Facts checked on 2027-01-01 in FlashRaw 0.7.3 (af1b027) and dnglab (1da3b50), by reading code and documentation. No file was decoded for this record.

## Context

Tank needs a decoder that is independent from the rest of the pipeline. Besides ORF, DNG and ARW, Paolo wants Apple ProRAW, Sigma X3F (Foveon) and monochrome RAW files, all in the MVP.

## Decision

Use [FlashRaw](https://github.com/ybouane/flashraw) first and keep [Rawler](https://github.com/dnglab/dnglab/tree/main/rawler) as the backup, both behind Tank's own decoder interface. Tank takes the sensor data and metadata from the decoder; demosaicing and colour belong to Tank.

## Alternatives

| | FlashRaw | Rawler | LibRaw |
| --- | --- | --- | --- |
| Language and licence | Rust, MIT or Apache-2.0 | Rust, LGPL-2.1 | C++, LGPL-2.1 or CDDL-1.0 |
| Apple ProRAW | Yes | iPhone 12 Pro file decoded in FlashRaw's benchmark | iPhone 12 Pro file decoded in FlashRaw's benchmark |
| Sigma X3F | Yes, Merrill and Quattro included | Not implemented | Not checked |
| Monochrome | Yes: Leica, Pentax and Ricoh; Phase One Achromatic is experimental | Yes: Leica, Pentax and Ricoh | Not checked |
| First release on crates.io | October 2026 | January 2024 | Not a Rust crate |

FlashRaw also decodes single regions and limits allocations on malformed files. Its published benchmarks, run by its author, show it about three times as fast as Rawler 0.8.0 at decoding.

## Consequences

- Tank can develop an X3F as monochrome: FlashRaw gives the three sensor layers before any colour conversion, and Tank combines them. The layer weights are settled in M1, starting from the mix with the least noise; the user can change them. SIGMA Photo Pro's monochrome mode is a visual reference only, because Sigma does not document its method.
- X3I files are not supported. They hold seven X3F exposures, and FlashRaw accepts only the X3F signature. Paolo left them as a possible evolution after the MVP.
- X3F has no backup: Rawler recognises the format but does not decode it.
- FlashRaw is young and mostly written by one person. Pin its version, and never let its types cross the decoder interface.
- The pipeline must accept mosaic, linear RGB, three-layer and single-channel data.
- ProRAW carries a local tone map. Paolo decided on 2027-01-02 to ignore it in the MVP, in keeping with scene-referred data.

## Validation

Before integration, compare the two decoders sample by sample on E-M1 Mark III ORF files, and on ARW, ProRAW and monochrome samples. Check black and white levels, crops and white balance too. For X3F colour, the reference is SIGMA Photo Pro in neutral style.
