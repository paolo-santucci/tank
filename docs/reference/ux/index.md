# UX reference wiki

Criteria for every choice about Tank's interface: layout, controls, feedback, wording, shortcuts, visual style and the way an AI client acts in the app. It combines research on photographic and creative software, accessibility standards, conventions of existing RAW developers and the GNOME Human Interface Guidelines (HIG).

**This wiki gives criteria. It does not decide Tank's interface.** Specifications approved by Paolo and accepted ADRs win over any page here.

## When the GNOME HIG applies

The graphical toolkit is not chosen yet. Paolo decided on 2027-01-02 that the HIG is a constraint **only if Tank uses libadwaita**.

| Situation | Rules labelled `hig` only | Rules with any other label |
| --- | --- | --- |
| libadwaita chosen | Follow them | Follow them, by weight of the label |
| Another toolkit chosen | No longer binding. Use one only if it is good for Tank on its own merits, and do not cite GNOME as the reason | Still valid; ignore the `hig` part |
| Toolkit still open (now) | Note them, but do not treat them as settled or use them to exclude a toolkit | Valid |

[gnome-hig](gnome-hig.md) and [gnome-widgets](gnome-widgets.md) matter only with libadwaita. The [accessibility](accessibility.md) targets hold with every toolkit, including those whose only source here is the HIG. If another toolkit is chosen, add its own guidelines as a source and review the `hig` rules one by one.

## How to use it

1. Find your task in the table and read only the pages it names. Each page stands on its own.
2. Apply the rules that fit and cite them by ID (for example `CTL-3`) in the proposal, specification or pull request.
3. If rules conflict, use the priority order in [principles](principles.md), then check [convention-conflicts](convention-conflicts.md).
4. If no rule fits, say so. Propose a choice and label it as a hypothesis; do not invent a guideline.
5. Before presenting a screen, go through the [review-checklist](review-checklist.md).

| Task | Read |
| --- | --- |
| Any interface decision | [principles](principles.md) |
| Window structure, workspaces, panels, enabling modules | [workspaces-and-modules](workspaces-and-modules.md) |
| Grid, folder tree, selection, metadata panel | [library-browsing](library-browsing.md) |
| Viewing one photograph, zoom, overlays | [image-canvas](image-canvas.md) |
| Sliders, numeric fields, curves, colour picker, module headers | [adjustment-controls](adjustment-controls.md) |
| Undo, history, presets, variants, before/after | [exploration-and-history](exploration-and-history.md) |
| Colours, theme, typography, density, motion, aesthetics | [visual-design](visual-design.md) |
| Monitor profile, soft proof, clipping and gamut warnings, print | [colour-viewing-and-proofing](colour-viewing-and-proofing.md) |
| Speed, previews, progress, messages, errors, empty views | [feedback-and-performance](feedback-and-performance.md) |
| Move, rename, remove, trash, export, overwrite | [file-safety](file-safety.md) |
| Shortcuts, pointer, touch, scroll | [input-and-shortcuts](input-and-shortcuts.md) |
| Contrast, focus, screen reader, motion, target size | [accessibility](accessibility.md) |
| Labels, messages, terminology, translation | [writing](writing.md) |
| MCP server, permissions, actions taken by a model | [ai-assisted-use](ai-assisted-use.md) |
| What the HIG says (libadwaita only) | [gnome-hig](gnome-hig.md) |
| Which GNOME widget to use (libadwaita only) | [gnome-widgets](gnome-widgets.md) |
| Photo-software habit against GNOME rule | [convention-conflicts](convention-conflicts.md) |
| Map, Print and Tethering workspaces | [later-workspaces](later-workspaces.md) |
| Reviewing a screen or a pull request | [review-checklist](review-checklist.md) |
| Where a statement comes from | [sources](sources.md) |

## Evidence labels

Every rule carries one or more labels, so a strong requirement is not confused with a habit.

| Label | Meaning | Weight |
| --- | --- | --- |
| `standard` | Accessibility or technical standard | Depart only with a written reason |
| `hig` | GNOME HIG, paraphrased | Binding only if libadwaita is chosen; see [above](#when-the-gnome-hig-applies) |
| `study` | Finding of a cited study | Strong for the situation studied; check that Tank's is similar |
| `guide` | Published expert guidance | Good default |
| `convention` | Behaviour of existing photo software | Useful for familiarity; not proof of quality |
| `inference` | Our reasoning from Tank's principles and the sources | Weakest: test it, and replace it when evidence arrives |

WCAG is written for web content. Tank uses it as a measurable target, not because it is formally required for a desktop application.

## Maintaining the wiki

The structure follows the [LLM wiki pattern](sources.md#karpathy-llm-wiki): external sources stay untouched, agents maintain these pages, and this section sets the rules.

- **Add a source:** read it, add it to [sources](sources.md) with access date and limits, update every page it affects, then add a line to [log](log.md). Paraphrase: the repository is public and must not contain copied text.
- **Answer a question:** if the answer will be needed again, add it to the right page instead of leaving it in a conversation.
- **Check the wiki** when a specification changes or a GNOME release matters: look for contradictions, stale statements, broken links, pages missing from this index, rules without a label. Record the check in the log.
- Keep one subject per page and aim for under 900 words. Never reuse or renumber a rule ID; mark a withdrawn rule as withdrawn.
- When Paolo decides something, record it in the specification or an ADR, and link it from here. Do not turn a rule into a decision.
