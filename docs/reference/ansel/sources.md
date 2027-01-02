# Sources

All sources were read on 2027-01-02 from Git clones, at the commits below. Links in the pages point to those commits, so they keep showing the text that was read.

<a id="dev-notes"></a>**Developer notes**: [`doc/` in aurelienpierreeng/ansel](https://github.com/aurelienpierreeng/ansel/tree/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc), commit `61098f4`, 2026-12-31. Published with the API reference at `dev.ansel.photos`, which was not read.

<a id="manual"></a>**User manual**: [aurelienpierreeng/ansel-doc](https://github.com/aurelienpierreeng/ansel-doc/tree/03e29bc8c3e7cccf514b53dc61baa0dc26ffb325/content), commit `03e29bc`, 2026-11-17. Source of `ansel.photos/en/doc`.

<a id="website"></a>**Website articles**: [aurelienpierreeng/ansel-website](https://github.com/aurelienpierreeng/ansel-website/tree/52140f808c017842ef44a415674d8361ac2d61a5/content), commit `52140f8`, 2027-01-02.

To get the originals:

```sh
git clone --filter=blob:none https://github.com/aurelienpierreeng/ansel.git
git clone https://github.com/aurelienpierreeng/ansel-doc.git
git clone https://github.com/aurelienpierreeng/ansel-website.git
```

Keep the clones outside Tank's repository.

## Licences

| Source | Licence found | Consequence |
| --- | --- | --- |
| Developer notes | GPLv3 `LICENSE` in the repository | Text may be reused under GPLv3 with attribution |
| User manual | GPLv3 `LICENSE`; its first page says it derives from the darktable 4.0 manual and is released under GPL 3.0 | Same |
| Website articles | No licence file; the site states that it is copyrighted | **Do not copy text or images** |

It was not established whether the first two allow later versions of the GPL. Tank is GPL-3.0-or-later, so copied text might have to stay under version 3 only. This wiki avoids the question: it paraphrases facts and copies no passages.

The same care applies to code. Before porting any, check the licence header of that file, keep its notices and record the origin.

## Reliability

- **Developer notes** are graded by their own [README](https://github.com/aurelienpierreeng/ansel/blob/61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d/doc/README.md). On 2026-09-29, 17 files were checked claim by claim and then audited; 15 were checked and corrected, after 106 wrong claims were found; 25 were checked only by script. Here, `audited` marks the first group and `dev-note` the other two. Some sections were added later than that audit.
- **User manual**: partly out of date, as noted on the pages concerned. Much of it predates Ansel's split from darktable.
- **Website articles**: written by the main developer, who also writes polemically about darktable and other projects. Only technical content was used.
- **Measurements** were made by Ansel's developers on their own hardware. Nobody has repeated them for Tank.

<a id="karpathy-llm-wiki"></a>**Structure**: [LLM wiki pattern](https://gist.github.com/karpathy/442a6bf555914893e9891c11519de94f) by Andrej Karpathy: sources stay untouched and agents maintain the pages.
