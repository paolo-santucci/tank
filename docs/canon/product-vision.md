# Product vision: Tank

> **Status:** Draft
> **Last updated:** 2027-01-02
> **In one sentence:** An open-source RAW photo manager and developer for Linux, built to fit one photographer's way of working, from the file to a print that gives back the scene.

## Audience and problem

- **Who:** Paolo, a photographer on Linux who makes fine-art prints. Others are welcome, but Paolo's needs decide.
- **Problem:** Today's tools are ugly or awkward, and Paolo does not feel like using them.
- **Today they:** develop photographs in darktable, Ansel or RawTherapee, which are general tools and not shaped around one person's way of working.
- **Not for:** people who want a finished look in one click.

## North star

**NS.** The print in my hand gives back the light and material of the scene I photographed, without looking digital.

Highlights and shadows fade gradually, as on slide film, colors stay faithful to the scene, and surfaces keep their texture. This rules out effects that draw attention to the processing.

## User promises

- **P1. Rendering that holds up.** My photographs look as good in Tank as in the programs I used before, or better. *You can tell it holds when:* in a blind comparison, at least 15 of 20 photographs are judged equal or better.
- **P2. Photographs are safe.** Tank never writes inside a photograph, deletes only through the system trash, and can undo moves and renames. *You can tell it holds when:* originals are bit-for-bit identical after any session, and a batch rename can be reversed after a restart.
- **P3. A predictable print.** What I see on screen tells me how the print will look on my paper. This holds from the Print module onward, not in the MVP. *You can tell it holds when:* the first print matches the soft proof closely enough that I do not redo it.
- **P4. Controls that respond at once.** Moving a slider changes the image with no wait I can notice. *You can tell it holds when:* the preview updates within 16 ms on the reference computer. This target has not been measured yet.

## Strategic bets

- **B1. Beauty gets used.** We believe a beautiful, comfortable app is used more than a capable but awkward one. So we invest in the design of every screen. We give up features, because each screen takes longer. We would be wrong if Paolo keeps opening the other programs.
- **B2. Few modules, one at a time.** We believe a small set of modules, each tested before the next, beats a complete program. So we invest in independent modules that can be switched off. We give up tools that others already have, for a long time. We would be wrong if a missing tool regularly sends Paolo back to another program.
- **B3. An assistant that saves time.** We believe an AI assistant can do the basic preparation of photographs and make testing Tank more efficient, reducing time at the computer. So we invest in making every module readable and controllable by a model. We give up speed of development, because each module needs that interface. We would be wrong if the assistant goes unused a few months after it is available.

## Non-goals

- **NG1. No AI-made images.** We will not generate or alter image content with AI, even though other editors make it an easy way to fix a photograph. An assistant may move Tank's own controls (B3), but may not invent pixels.
- **NG2. No HDR look.** We will not offer exaggerated local contrast or flattened dynamic range, even though it makes an image striking at first glance. Extreme highlights and shadows may be lost, as long as the transition is natural.
- **NG3. No layers or photomontage.** We will not build layer-based retouching or compositing, even though it would avoid a trip to another editor.

## Decision principles

- **D1. Safety over everything.** When a feature, a speed gain or a shortcut puts a photograph at risk, choose the photograph, because a lost original cannot be remade.
- **D2. The photograph over our own code.** When rendering quality conflicts with speed or with using our own algorithm, choose quality, because the picture matters more than who wrote the curve.
- **D3. Speed over beauty.** When a visual refinement slows the response, choose the response, because waiting breaks the work.
- **D4. Beauty over more features.** When a new feature conflicts with finishing an existing screen, finish the screen, because of B1.
- **D5. Daily comfort before print tools.** When choosing the next module after the MVP, choose library modules such as rating, tags and search before soft proofing, because Tank has to be comfortable every day first. The print stays the destination (NS).

### Priority order

When principles or promises pull in different directions, resolve them in this order:

1. D1: nothing justifies losing or altering an original.
2. D2: rendering quality is the reason for the print.
3. D3: a slow tool is not used, however attractive.
4. D4: fewer features, each one finished.
5. D5: it sets the order of modules, and yields to everything above.

## Positioning and story

- **Positioning:** For a photographer on Linux who wants a tool that fits, Tank is a RAW photo manager and developer designed around one way of working, from library to print. Unlike darktable, Ansel and RawTherapee, it does not try to serve every photographer.
- **Why this exists:** "Why settle for a generic tool if I can have one made to measure?"
- **What sets it apart:** one photographer's needs settle every decision; beauty ranks above the number of features; every module is built to be used by an assistant as well as by hand.

## Success signals

- **S1.** Paolo develops every new photograph in Tank without opening darktable, Ansel or RawTherapee (supports NS, B1, B2). Target: three months in a row.
- **S2.** The blind comparison in P1 is passed at the end of the MVP (supports P1). Target: 15 of 20, as approved in the MVP specification.

## Open questions

- Is AI-based noise reduction allowed? *Why it matters:* it may or may not count as altering content under NG1. *Who can answer:* Paolo, before the noise reduction module.
- What must the library offer before work on Print begins? *Why it matters:* without a limit, D5 could postpone P3 and the north star indefinitely. *Who can answer:* Paolo, after the MVP.
- Which basic preparation may the assistant do without asking each time? *Why it matters:* it decides how much time B3 can save. *Who can answer:* Paolo, after trying the MVP.
