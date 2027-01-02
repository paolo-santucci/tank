@AGENTS.md

## Claude Code

- `AGENTS.md`, imported above, holds every project rule. Add shared rules there; keep this file for instructions that only concern Claude Code.
- When a skill or plugin gives generic advice that conflicts with `AGENTS.md`, follow `AGENTS.md`. In particular, its helper policy wins over advice to extract many small functions.

## UX reference

For every choice that affects the user experience (layout, controls, feedback, wording, shortcuts, visual style, accessibility, actions taken through MCP), consult the wiki in `docs/reference/ux/` before proposing or implementing anything:

1. Start from [`docs/reference/ux/index.md`](docs/reference/ux/index.md) and read only the pages it lists for the task.
2. Cite the rules you apply by ID (for example `CTL-3`) and explain any departure.
3. Check the result against `docs/reference/ux/review-checklist.md`.

The wiki gives criteria, not decisions: Paolo's requests, `AGENTS.md`, approved specifications and accepted ADRs win over it. When new evidence appears, update the wiki by following the maintenance rules in its index. The toolkit is not chosen yet. The GNOME HIG binds Tank **only if libadwaita is chosen**: in that case the live HIG is the authority on GNOME details, and the GNOME HIG skill helps when it is available. With any other toolkit, rules based only on the HIG stop being a constraint; the toolkit-independent criteria always apply. The index explains how to tell them apart.
