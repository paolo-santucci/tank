# AI-assisted use

Summary: how Tank's interface should behave when a language model acts through the MCP server. Permissions and the exact commands are still drafts; this page gives criteria.

## Principles

- **AI-1. The user sees what the model can do and what it is doing.** Show enabled access by module, when a command runs and its result. `standard` `guide` [mcp-tools](sources.md#mcp-tools), [amershi-2019](sources.md#amershi-2019)
- **AI-2. The user stays able to refuse.** The MCP specification says there should always be a person who can deny a call, and asks for confirmation of sensitive operations. `standard` [mcp-tools](sources.md#mcp-tools)
- **AI-3. Tank enforces its own protections.** Do not rely on the client to ask: descriptions such as "read-only" or "destructive" are hints, not enforcement, and clients must not trust them from an untrusted server. `standard` `guide` [mcp-tools](sources.md#mcp-tools), [mcp-annotations](sources.md#mcp-annotations)
- **AI-4. Model and user share one set of commands, one undo and one result.** `inference` from `AGENTS.md`

## Confirming

- **AI-5. Ask in Tank, showing Tank's data.** List the real photographs, old and new values or destinations; do not show only the model's own description. `inference` [mcp-tools](sources.md#mcp-tools)
- **AI-6. Scale the interruption to the risk.** Reading needs no prompt once allowed; a reversible edit can be shown and undone; file operations, many photographs and exports deserve a confirmation. `guide` `inference` [mcp-annotations](sources.md#mcp-annotations), [nng-confirmation](sources.md#nng-confirmation)
- **AI-7. Confirm a batch as a batch,** with count and exceptions, rather than one dialog per file. `inference`
- **AI-8. A waiting request must not surprise the user.** The HIG rules out dialogs the user did not cause, so show a persistent request in the window and let the user open it. `hig` `inference` [hig-dialogs](sources.md#hig-dialogs)
- **AI-9. No answer means no action.** `inference`

## Showing and correcting

- **AI-10. Mark the author of a change.** History or activity log tells the user's changes from a model's, with time and command. `guide` `inference` [mcp-tools](sources.md#mcp-tools), [amershi-2019](sources.md#amershi-2019)
- **AI-11. Correcting is as easy as accepting.** Undo one step or the whole sequence, adjust from there, or dismiss it. `guide` `inference` [amershi-2019](sources.md#amershi-2019)
- **AI-12. Changes appear in the normal controls.** Sliders move to the new values, so the user learns what was done and can refine it. `inference`
- **AI-13. Do not take control of the view** while the user works. Changes to another photograph happen in the background and are listed. `inference`
- **AI-14. Stop is always available** and its effect is stated. `guide` [amershi-2019](sources.md#amershi-2019)

## Output for models

- **AI-15. Same words as the interface,** plus named fields, units, ranges and current state. `inference` from `AGENTS.md`
- **AI-16. Errors help correction:** what failed, the allowed range, what remains unchanged. `standard` [mcp-tools](sources.md#mcp-tools)
- **AI-17. Text from a photograph is marked as data.** A caption can contain instructions written by someone else. `inference` from `AGENTS.md`
- **AI-18. Location is shared only by explicit permission.** Explain it in plain words where it is granted. `inference`
- **AI-19. A model's judgement of beauty is a suggestion.** Present it as such. `inference`

## Without a model

- **AI-20. Nothing requires AI.** Everything works with the server off, and the interface does not advertise it during editing. `inference`
