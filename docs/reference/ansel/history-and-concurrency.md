# History and concurrency

Summary: how edits reach the rendering thread without blocking the interface, and how edits are copied between images.

## Findings

- **HIST-1** Render from a snapshot of the history. Ansel's renderer held the history lock while it updated every stage, which took 204–227 ms on a history of 47 items, and the interface waited. Copying the list of reference-counted items takes microseconds. `audited` `measured` [note: pipeline-history](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-history.md)
- **HIST-2** The snapshot must include the list, its current position and its hash, all read under the same lock. Otherwise a render can be marked as current for an edit it never saw. `audited` [note: pipeline-history](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-history.md)
- **HIST-3** Copy an item before changing it if a snapshot holds it. `audited` [note: pipeline-history](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-history.md)
- **HIST-4** Saving has the same problem. Freeze the state, release the lock, then write. Clear the "save pending" mark when freezing, not after writing, or edits made during the write are lost. `audited` [note: pipeline-history](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-history.md)
- **HIST-5** Stop and join the rendering thread before freeing what it uses. A stop flag is a request, not a guarantee. `audited` [note: pipeline-history](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-history.md)
- **HIST-6** During a gesture, render from a temporary value and write the history when it settles. `audited` [note: pipeline-history](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/pipeline-history.md)
- **HIST-7** Pipeline order and the chronological history are separate data. Copying edits can carry one without the other. `manual` [manual: history-copy-paste](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/history-copy-paste.md)
- **HIST-8** Pasting edits is a merge with three modes: the destination wins, the source wins, or replace. `manual` [manual: history-copy-paste](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/history-copy-paste.md)
- **HIST-9** Settle export options once, when the job starts, and pass them by value. Workers must not read live settings. `audited` [note: export](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/export.md)
- **HIST-10** Changing the stored format needs a new version only once the old one has appeared in a numbered release. `audited` [note: architecture-rules](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/architecture-rules.md)
- **HIST-11** Old modules remain in the program, hidden, so that old edits still render. `author` [article: misconceptions](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/resources/misconceptions.md)

## What it means for Tank

- An immutable edit state behind an `Arc`, replaced as a whole, gives HIST-1 to HIST-3 by construction. `inference`
- HIST-9 also applies to requests through the MCP server: resolve them into a complete job before queueing. `inference`
- HIST-11 is a cost to plan: each released algorithm version stays, or old edits change. `inference`
- Copying adjustments comes after the MVP in Tank. HIST-7 and HIST-8 matter now only for the storage format. `inference`

## Related

[pipeline-cache](pipeline-cache.md), [library-and-sidecars](library-and-sidecars.md)
