// Which tabs of the desktop window stay drawn while another shows (card 961; decision 0007).
//
// A tab shown again is drawn as it was left in the frame it is pressed in: the last few shown stay on the page, hidden
// (`.view[data-away]`, `content-visibility: hidden` and `inert`: nothing laid out, painted or reached), each doing
// nothing while it is away (`away.ts`). Older ones are taken off the page as every tab was before, and drawn
// again from what they kept (`returned.ts`). How many stay is held to a count and to how much they draw, so that a
// window of many tabs of large pages does not grow without end. Worked out from plain values here; the window keeps
// them (`workbench.tsx`). In a browser one thing shows at a time (`inplace.ts`) and nothing stays.

/** How many tabs not showing stay drawn, the latest shown first. */
export const KEPT_AWAKE = 4;

/** How many elements those hidden may come to between them: past it, the one shown longest ago is let go of first. */
export const AWAKE_NODES = 40_000;

/**
 * The tabs shown, the latest first, once `showing` show: each of them first, in the order given, then what was shown
 * before, each once; only tabs still `open`, and no more than `most` beyond those showing.
 */
export function shownLately(was: readonly string[], showing: readonly string[], open: ReadonlySet<string>, most = KEPT_AWAKE): string[] {
  const seen = new Set<string>();
  const order = [...showing, ...was].filter((key) => open.has(key) && !seen.has(key) && seen.add(key));
  return order.slice(0, showing.filter((key) => open.has(key)).length + most);
}

/** The tabs that stay drawn while hidden: those shown lately that are not showing, the latest first. */
export function awayOf(lately: readonly string[], showing: readonly string[]): string[] {
  return lately.filter((key) => !showing.includes(key));
}

/**
 * The hidden tabs that stay, the latest first, where each draws `nodes` of them: as many as come to no more than
 * `budget` between them, the one shown longest ago let go of first. One that draws more than the whole budget alone is
 * let go of too.
 */
export function withinBudget(away: readonly string[], nodes: (key: string) => number, budget = AWAKE_NODES): string[] {
  const kept: string[] = [];
  let total = 0;
  for (const key of away) {
    const own = nodes(key);
    if (total + own > budget) break;
    total += own;
    kept.push(key);
  }
  return kept;
}
