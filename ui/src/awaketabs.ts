// The tabs of the desktop window kept drawn while away (card 961, `awake.ts`; decision 0007): which they are, as tabs
// are shown, closed, and let go of for room.
import { effect, signal } from '@preact/signals';
import { AWAKE_NODES, KEPT_AWAKE, awayOf, shownLately, withinBudget } from './awake.ts';
import { desktop } from './desktop.ts';
import { inPlace } from './inplace.ts';
import { groups } from './panes.ts';
import { layout, tabKey, tabs } from './store.ts';

/** How many stay drawn: as many as the window says, where it says. */
const most = typeof desktop?.awake === 'number' && desktop.awake >= 0 ? Math.floor(desktop.awake) : KEPT_AWAKE;

/** The tabs shown, the latest first, those showing now among them. */
const lately = signal<string[]>([]);
/** Those let go of for room, or because more was said than is held for them, until they show again. */
const letGo = signal<ReadonlySet<string>>(new Set());

/** The tabs showing now: each group's own. */
const showingNow = (): string[] => groups(layout.value).flatMap((entry) => (entry.active ? [entry.active] : []));

if (!inPlace)
  effect(() => {
    const showing = showingNow();
    const open = new Set(tabs.value.map(tabKey));
    lately.value = shownLately(lately.peek(), showing, open, most);
    const gone = letGo.peek();
    if (showing.some((key) => gone.has(key))) letGo.value = new Set([...gone].filter((key) => !showing.includes(key)));
  });

/** The tabs kept drawn though not showing, the latest first: none in a browser. */
export function awayNow(): string[] {
  if (inPlace) return [];
  const gone = letGo.value;
  return awayOf(lately.value, showingNow()).filter((key) => !gone.has(key));
}

/** Takes a tab away off the page, to be drawn anew as it shows. */
export function letGoOfAway(key: string): void {
  if (!letGo.peek().has(key)) letGo.value = new Set([...letGo.peek(), key]);
}

/** Lets go of those away past what they may draw between them (`AWAKE_NODES`), the one shown longest ago first, as `nodes` counts each. */
export function keepWithin(nodes: (key: string) => number, budget = AWAKE_NODES): void {
  const away = awayNow();
  const kept = new Set(withinBudget(away, nodes, budget));
  for (const key of away) if (!kept.has(key)) letGoOfAway(key);
}
