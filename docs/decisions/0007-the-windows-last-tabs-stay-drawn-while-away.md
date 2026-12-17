# 0007: The desktop window's last few tabs stay drawn while away

## Status

superseded by [0050](0050-mythwright-ships-no-client.md)

## Date

2026-12-05

## Context

Until now a view was on the page only while its tab showed. Showing another tab took the view off the page, and
showing it again made it anew, from what it had kept by its tab (`ui/src/returned.ts`). This was on purpose, as
`returned.ts` said: a view kept alive off the page would go on following what is said, and the checks would find two
of everything.

The owner, 2026-12-05 (card 961): every tab switch in the desktop window repainted its content and showed a loader,
which Notion does not do, and a window of many tabs with a lot of content must still be fine. Measured on a factory
of 26 large pages:

- a switch took a median of 57 to 65 ms (3 to 5 frames) before its content was drawn with no loader;
- every page drew a read-only editor with `aria-busy` while it joined its room again, and then built the real one.

## Decision

In the desktop window the last few tabs shown stay drawn while another shows. There are four of them, fewer where
their elements pass 40,000 between them, and the one shown longest ago goes first. Each is hidden where it stands
(`.view[data-away]`: `content-visibility: hidden`, `inert`, not seen), and shown again it is drawn in the frame it is
pressed in, with nothing made anew.

A view away does nothing:

- what is said is held for it and handed over in order as it shows, or past 500 it is let go of to be drawn anew;
- keys pressed are not its;
- its clocks do not tick;
- a page says it is gone from its room's people.

Older tabs are taken off the page as before and drawn again from what they kept. In a browser one thing shows at a
time and nothing stays.

## Reasons

- A tab shown again the way people expect from Notion and from browsers: as it was, at once, with no loader and no
  repaint. Drawing it again from what was kept cannot be that fast for a large page, since building its editor takes
  frames.
- What `returned.ts` feared is held by the view knowing it is away (`ui/src/away.ts`): it follows nothing while
  away, and lookups from outside a view skip those away (`SHOWN_VIEW`).
- Memory is held to a figure by count and by elements, so a window of many tabs of large content stays bounded.

## Alternatives considered

- **Every tab drawn anew from what it kept, faster.** Keeping the page's room joined across a remount removes the
  placeholder, but building a large editor again still takes several frames, and every switch still repaints.
- **Every open tab kept drawn.** Unbounded: thirty large pages are thirty editors and their DOM all day.
- **Hidden with `display: none`.** It loses where each part was scrolled and lays the view out anew as it shows;
  `content-visibility: hidden` keeps both and skips the work.
- **Moved off the document while away.** It would keep lookups from finding it, but a frame moved is loaded again and
  scroll is lost.

## Consequences

- A view drawn for a tab is told whether it is away. Anything new in a view that follows what is said uses
  `useEvents`, and a listener on the window or a clock asks `useAwayRef`, so that nothing is done while it is away.
- A lookup from outside a view of the view showing asks `SHOWN_VIEW`, never a bare `.view`.
- The resting rate (card 956) does not rise with tabs away: they keep no clock and follow nothing.
- How many stay is what the window says where it says (`Desktop.awake`). The client's checks run as the window with none
  (`ui/scripts/windowed.ts`), so that what each asks of the page finds what shows alone. `tabswitch.mjs`, which frames
  its page itself, holds the tabs kept drawn: a new check of something drawn in a tab that may be away says so, and frames
  its page as that one does.

## Where it lives

- `ui/src/awake.ts`: which tabs stay, and the figures (with `awake.test.ts`).
- `ui/src/awaketabs.ts`: the window keeping them.
- `ui/src/workbench.tsx`: drawing them away.
- `ui/src/away.ts`: what a view is told.
- `ui/src/ui.tsx`: `useEvents` holding what is said.
- `ui/src/returned.ts`: what is kept for the tabs that are not.
- `ui/scripts/tabswitch.mjs`: the client check.
