# Feedback and performance

Summary: response times, previews, progress and messages.

## Response times

| Time | What the user feels | Use in Tank |
| --- | --- | --- |
| up to 0.1 s | "I am doing it" | Preview during a drag, selection, key press, undo |
| up to 1 s | A delay, but thought continues | Opening a photograph, changing workspace |
| over 1 s | Waiting | Show that work is going on, keep the interface usable |
| over 10 s | Attention leaves | Progress with amount done and a way to cancel |

`guide` [nng-time-scales](sources.md#nng-time-scales), [nng-complex-apps](sources.md#nng-complex-apps). The third column is an `inference`. The HIG sets its own thresholds: no indicator under about 3 s, a spinner above that, a progress bar for work over about 30 s. `hig` [hig-spinners](sources.md#hig-spinners), [hig-progress](sources.md#hig-progress) For a known number of files, prefer a count early. These are perception targets, not benchmarks of Tank.

## Previews

- **FBK-1. Quick then accurate.** Show a reduced-quality render during interaction, then replace it. `inference` [side-views-2002](sources.md#side-views-2002)
- **FBK-2. The quick render must not mislead.** Same colour and tone as the final one, less detail only. Some filters look different at small scale, so check each one. `study` `inference` [side-views-2002](sources.md#side-views-2002)
- **FBK-3. Mark a provisional image** if the final one takes noticeable time, without flicker. `inference`
- **FBK-4. Drop outdated work.** Only the latest value matters; the picture must not replay old positions. `inference`
- **FBK-5. Never block input on rendering, decoding or disk access.** `inference`
- **FBK-6. Prepare neighbours in advance** when browsing, within a memory limit. `inference`

## Choosing the message

Use the lightest one that works.

| Situation | Form |
| --- | --- |
| Result visible in place | Nothing more |
| A finished action, possibly with Undo | Toast |
| A lasting state: disk missing, no monitor profile | Banner or a mark in place |
| Background work | Inline progress near what it concerns |
| Long work finished while the app is out of sight | System notification, also visible in the app |
| A choice needed to go on | Dialog, as a response to a user action |

`hig` [hig-toasts](sources.md#hig-toasts), [hig-banners](sources.md#hig-banners), [hig-notifications](sources.md#hig-notifications), [hig-dialogs](sources.md#hig-dialogs)

- **FBK-7. Never open a dialog unexpectedly.** `hig` [hig-dialogs](sources.md#hig-dialogs)
- **FBK-8. Do not rely on a toast for something the user must act on:** it disappears. `hig` [hig-toasts](sources.md#hig-toasts)

## Progress

- **FBK-9. Count in the user's units:** "340 of 1,200 photos". `hig` [hig-progress](sources.md#hig-progress)
- **FBK-10. Long or heavy work can be cancelled,** and the interface states what has already been done. `hig` `inference` [hig-progress](sources.md#hig-progress)
- **FBK-11. Combine parallel jobs into one indicator,** with details on request. `hig` [hig-progress](sources.md#hig-progress)
- **FBK-12. Indexing never blocks browsing** of what is already indexed. `inference`

## Errors

- **FBK-13. Say what happened, to which file, what is safe and what to do next.** `guide` [nng-heuristics](sources.md#nng-heuristics), [nng-complex-apps](sources.md#nng-complex-apps)
- **FBK-14. One bad file does not stop the others.** Mark it where it sits and summarise at the end. `inference`
- **FBK-15. Report partial results exactly:** done, not done, and why. `inference` → [file-safety](file-safety.md)
- **FBK-16. A fallback that changes the image is announced.** `inference` from the error rules in `AGENTS.md`
- **FBK-17. Technical detail is available on request** and can be copied. `guide` [nng-confirmation](sources.md#nng-confirmation)

## Empty views

- **FBK-18. Say what belongs here and offer the action that fills it,** such as adding a folder. `hig` [hig-placeholders](sources.md#hig-placeholders)
- **FBK-19. Distinguish empty, still loading, unavailable and filtered out.** `inference`
