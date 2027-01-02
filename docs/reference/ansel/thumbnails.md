# Thumbnails

Summary: colour, invalidation and threading rules for the image grid.

## Findings

- **THUMB-1** Store the colour space with each thumbnail. Ansel keeps managed thumbnails in Adobe RGB and converts them for the screen. Thumbnails stored in display space are wrong as soon as the monitor profile changes. `dev-note` [note: thumbnail_color_management](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/thumbnail_color_management.md)
- **THUMB-2** An embedded JPEG is fast, but shows the camera's rendering. Ansel offers three sources: always the RAW, the embedded JPEG until the image is edited, always the JPEG. `manual` [manual: thumbnails](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/digital-asset-management/thumbnails.md)
- **THUMB-3** Ansel does not compare hashes when it reads a thumbnail, so every operation that changes an edit must invalidate it explicitly. Forgotten calls leave old thumbnails on screen. `audited` [note: image-mipmap-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-mipmap-cache.md)
- **THUMB-4** Duplicating an image and copying its edit must be one operation. Otherwise a thumbnail without the edit is rendered in between and stays. `audited` [note: image-mipmap-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-mipmap-cache.md)
- **THUMB-5** If the source setting changes during a render, discard the result. `audited` [note: image-mipmap-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-mipmap-cache.md)
- **THUMB-6** Never copy the developed view into the thumbnail while an overlay is displayed. `audited` [note: image-mipmap-cache](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/image-mipmap-cache.md)
- **THUMB-7** Say why a thumbnail is missing: file not found, unreadable, damaged, camera not supported, out of memory, processing error. The manual gives a remedy for each. `manual` [manual: thumbnails](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/views/lighttable/digital-asset-management/thumbnails.md)
- **THUMB-8** Create all the cells at once, but load an image only when its cell becomes visible. `author` [article: redesigning-lighttable-and-mipmap-cache](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/redesigning-lighttable-and-mipmap-cache/index.md)
- **THUMB-9** Cancel work for cells that disappear, and give way to the image being developed. `author` [article: redesigning-lighttable-and-mipmap-cache](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/redesigning-lighttable-and-mipmap-cache/index.md)
- **THUMB-10** Competition for the cache lock, not rendering, was what froze Ansel's grid. `author` [article: redesigning-lighttable-and-mipmap-cache](https://github.com/aurelienpierreeng/ansel-website/blob/52140f808c017842ef44a415674d8361ac2d61a5/content/news/redesigning-lighttable-and-mipmap-cache/index.md)
- **THUMB-11** Memory per thumbnail: 0.35 MiB at 360 × 225, 1.24 MiB at 720 × 450, 5 MiB at 1440 × 900. `manual` [manual: processing](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/processing.md)
- **THUMB-12** The disk cache reveals private pictures on a shared computer, so the manual mentions the risk beside the option. `manual` [manual: processing](https://github.com/aurelienpierreeng/ansel-doc/blob/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content/preferences-settings/processing.md)

## What it means for Tank

- Storing the hash of the edit in the thumbnail, and checking it on read, avoids the errors of THUMB-3 and THUMB-4. Ansel's experience shows the cost of the other design, not a proof of this one. `inference`
- Use the same error categories in the grid and in the MCP server's answers (THUMB-7). `inference`
- Tell the user when a thumbnail is the camera's JPEG and not Tank's rendering (THUMB-2). `inference`

## Related

[library-and-sidecars](library-and-sidecars.md), [icc-and-display](icc-and-display.md)
