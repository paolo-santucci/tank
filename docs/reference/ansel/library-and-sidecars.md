# Library and sidecar files

Summary: how Ansel divides the truth between its database, XMP files and the disk, and what made large libraries slow.

## Who holds the truth

- **LIB-1** Originals are opened read-only. Edits go to the database and to an XMP file beside the image. `manual` [manual: sidecar](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/digital-asset-management/sidecar.md)
- **LIB-2** After import the database wins: changes made to the XMP by another program are ignored and later overwritten, unless the user enables a check at start-up. `manual` [manual: sidecar](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/digital-asset-management/sidecar.md) [manual: storage](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/storage.md)
- **LIB-3** Versions of one image use one sidecar each: `name.ext.xmp` for the first, `name_nn.ext.xmp` for the others. `manual` [manual: sidecar](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/digital-asset-management/sidecar.md)
- **LIB-4** Lightroom's `name.xmp` is read and never written. Tags, colour labels, ratings and GPS data are imported. `manual` [manual: sidecar-import](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/digital-asset-management/sidecar-import.md)
- **LIB-5** Ansel does not follow files moved by other programs. They appear as missing until the folder is located again. `manual` [manual: import](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/getting-started/import.md)

## Scanning for changes

- **LIB-6** List each folder once instead of asking for each possible sidecar. For 1969 images over SMB the scan went from 102 s to 1.1 s. Running requests in parallel did not help. `measured` [note: xmp-crawler](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/xmp-crawler.md)
- **LIB-7** Scan in the background and never act on an incomplete listing: a network error looks like a deleted file. `dev-note` [note: xmp-crawler](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/xmp-crawler.md)
- **LIB-8** Use Unicode normalisation and case folding to find candidates, not to decide that two names are the same file. `dev-note` [note: xmp-crawler](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/xmp-crawler.md)

## Removing and importing

- **LIB-9** Removing images from the library can be undone: the rows, about 19 KiB per image, are set aside and restored under the same identifier. Save them before changing groups. `measured` [note: removal-undo](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/removal-undo.md)
- **LIB-10** An automatic import must not move what the user is looking at. `audited` [note: collection](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/collection.md)
- **LIB-11** Trash is the default for deleting files, and removing from the library is a separate action from deleting from disk. `manual` [manual: security](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/security.md)
- **LIB-12** Recommend a card reader over a camera connected by USB. Reading the file date is faster than reading EXIF, but another program may have changed it. `manual` [manual: import](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/getting-started/import.md)

## Database

- **LIB-13** Ansel keeps regular snapshots of the database, weekly and ten by default. `manual` [manual: storage](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/storage.md)
- **LIB-14** Load the metadata of a whole collection with one query. One query per thumbnail caused small stalls. `author` [article: redesigning-lighttable-and-mipmap-cache](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/redesigning-lighttable-and-mipmap-cache/index.md)
- **LIB-15** Interface modules contain no SQL. `audited` [note: architecture-rules](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/architecture-rules.md)
- **LIB-16** A failed read from the database is not proof that the image is missing. `audited` [note: image-mipmap-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-mipmap-cache.md)

## What it means for Tank

- Tank decided that the database is the source, that the XMP is written when the user saves, and that Tank asks when its fields in the XMP are newer ([ADR 0003](../../adr/0003-database-and-xmp.md)). LIB-2 matters for coexistence: Ansel can overwrite an XMP that Tank has changed, because its own database wins. Include this case in the tests. `inference`
- Tank moves and renames files itself, so the image, all its sidecars and the database entry change together or not at all. Ansel's naming (LIB-3) makes the set larger than one file. `inference`
- Tank writes `name.ext.xmp` and also reads `name.xmp`, as Ansel does. Two files with the same base name can share the second form, so test that case. `inference`
- LIB-6 to LIB-8 apply to any folder tree on a network drive. `inference`

## Related

[thumbnails](thumbnails.md), [history-and-concurrency](history-and-concurrency.md)
