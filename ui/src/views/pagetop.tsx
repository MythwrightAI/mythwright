// The one interface a page read or written in place has, whatever it is of:
// a page of a wiki (`topicpage.tsx`), a library's document (`docpage.tsx`)
// and a project's page run live (`livepage.tsx`).
//
// - **The top row** (`PageTop`): where it is at the left, and at the right
//   what the page offers, words after words and icons after icons, in the
//   theme's neutral greys, ending in the gear (`DrawerGear`). It stays in
//   sight as a page that scrolls whole is scrolled; its height is said on
//   the page as `--top-row` to what else stays in sight under it.
// - **The gear** opens the shared drawer (`store.ts`'s `drawer`) beside the
//   page, with what is of the thing beside what it says, a tab each
//   (`DrawerTabs`): Details, Comments, History, and on a running page its
//   Settings first. Which tab was last open is the page's tab's to keep.
//
// The page says what it has to its drawer as it is drawn (`saidTo`), and
// the drawer draws what its page said last, so that the two never read
// the same thing twice and the tab chosen outlives the drawer put away.

import { createPortal } from 'preact';
import type { ComponentChildren } from 'preact';
import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { drawer, tabs } from '../store.ts';
import { tabKey } from '../tab.ts';
import { classes } from '../util.ts';
import type { Drawer } from '../store.ts';
import { countSaid } from '../tabcounts.ts';
import { signs } from './signs.tsx';
import { SlideMark } from './slidemark.tsx';
import { bandSlot, MARK, useBanded, whereSlot } from '../drawerband.ts';

/** The nearest of `from` and what holds it that scrolls up and down, which a sticky row sticks in. */
function scrolling(from: HTMLElement): HTMLElement | null {
  for (let one: HTMLElement | null = from; one; one = one.parentElement) {
    if (/(auto|scroll)/.test(getComputedStyle(one).overflowY)) return one;
  }
  return null;
}

/**
 * The top of a page: where it is (`where`), and what it offers (`children`)
 * then the gear, at the right. `class` names the page's own kind of row.
 */
export function PageTop({ where, children, class: kind, inHead = false }: { where: ComponentChildren; children: ComponentChildren; class?: string; inHead?: boolean }) {
  const [row, setRow] = useState<HTMLDivElement | null>(null);
  // Its height is said to what else stays in sight under it as the page scrolls (`--top-row`).
  useEffect(() => {
    const page = row?.parentElement;
    if (!row || !page) return;
    // A sticky row stops at its scroller's padding, so what scrolls would show through that strip over it: the row,
    // and what stays in sight under it, are held up by as much (`--top-pad`), flush with the scroller's edge.
    const scroller = scrolling(page);
    const said = () => {
      page.style.setProperty('--top-row', `${row.offsetHeight}px`);
      page.style.setProperty('--top-pad', `${scroller ? parseFloat(getComputedStyle(scroller).paddingTop) || 0 : 0}px`);
    };
    const watching = new ResizeObserver(said);
    watching.observe(row);
    said();
    return () => {
      watching.disconnect();
      page.style.removeProperty('--top-row');
      page.style.removeProperty('--top-pad');
    };
  }, [row]);
  // What it offers is drawn in the head of this page's own drawer while it is open beside the page, which covers this
  // row on its side (`drawerband.ts`, card 1218); where it is stays at the left.
  const [mark, setMark] = useState<HTMLSpanElement | null>(null);
  // Peeked at in the drawer, its row goes up into the drawer's head, at its right (card 1218).
  const banded = useBanded(mark);
  const band = inHead ? bandSlot.value : banded;
  const acts = <div class="topic-head-acts">{children}</div>;
  // Peeked at in the drawer (`inHead`), where it is goes up into the drawer's head, and the row stays, empty, for what
  // is measured of it.
  const head = inHead ? whereSlot.value : null;
  return (
    <div ref={setRow} class={classes('topic-top page-top', kind, head && 'is-headless')}>
      {head ? createPortal(where, head) : where}
      <span ref={setMark} class={MARK} aria-hidden="true" />
      {band ? createPortal(acts, band) : acts}
    </div>
  );
}

/** The gear at the end of the top row: opens the page's drawer, or puts it away where it is open. */
export function DrawerGear({ open, label, onPress }: { open: boolean; label: string; onPress: () => void }) {
  return (
    <button type="button" class="ghost icon topic-drawer-open" aria-label={label} title={label} aria-expanded={open} onClick={onPress}>
      {signs.gear()}
    </button>
  );
}

/** One tab of a page's drawer: what it is kept as, what it is called, and how many it holds where that is said. */
export interface Pane<P extends string> {
  id: P;
  name: string;
  count?: number | null;
}

/**
 * The drawer's tabs, one row of them, as a card's drawer has them. `of`
 * names the thing, so that each tab's id is the page's own (`<kind>-pane-<tab>-<of>`).
 */
export function DrawerTabs<P extends string>({ panes, shown, label, kind, of, onChoose }: { panes: Pane<P>[]; shown: P; label: string; kind: string; of: string; onChoose: (pane: P) => void }) {
  return (
    <div class="view-tabs tabs-ruled">
      <div role="tablist" aria-label={label} class="view-tabs-list">
        {panes.map((pane) => (
          <button
            key={pane.id}
            type="button"
            role="tab"
            class={`view-tab record-tab ${kind}-pane-tab`}
            id={`${kind}-pane-${pane.id}-${of}`}
            data-tab={pane.id}
            aria-selected={shown === pane.id}
            aria-controls={`${kind}-${pane.id}-${of}`}
            onClick={() => onChoose(pane.id)}
          >
            <span class="tab-named">
              {pane.name}
              {countSaid(pane.count) && (
                <span class="tab-count" aria-hidden="true">
                  {countSaid(pane.count)}
                </span>
              )}
            </span>
          </button>
        ))}
        <SlideMark />
      </div>
    </div>
  );
}

/** The drawers opened for a page, by the thing each is of: a drawer given back to its tab is the same one. */
const ours = new WeakMap<Drawer, string>();

/** The thing the drawer `now` is of, where it was opened by a page's gear (`openPageDrawer`). */
export function pageOfDrawer(now: Drawer | null): string | null {
  return now ? (ours.get(now) ?? null) : null;
}

/** Opens the drawer of a page, for the thing `of`: it has no page to open out on, being only ever opened beside the page itself. */
export function openPageDrawer(of: string, made: Drawer): void {
  ours.set(made, of);
  drawer.value = made;
}

/**
 * The drawer of the page whose tab is `of` goes with that tab as it is closed. Opened from another group (a document's
 * comments asked for from its library beside it), it may be kept by the tab showing there, and would otherwise outlive
 * the page it is of.
 */
export function useDrawerGoesWith(of: string): void {
  useEffect(
    () => () => {
      if (pageOfDrawer(drawer.peek()) === of && !tabs.peek().some((tab) => tabKey(tab) === of)) drawer.value = null;
    },
    [of],
  );
}

/** What each page says last of its thing to its drawer, by the thing: `say` as the page is drawn, read by the drawer. */
export function saidTo<T>(): { said: Signal<Record<string, T>>; say: (of: string, now: T) => void; forget: (of: string) => void } {
  const said = signal<Record<string, T>>({});
  return {
    said,
    say: (of, now) => void (said.value = { ...said.peek(), [of]: now }),
    // What a page said holds what it draws (each setter of it): let go of as the page goes, or every page shown since
    // the window was opened would be kept with all it drew (card 961).
    forget: (of) => {
      if (!(of in said.peek())) return;
      const { [of]: _gone, ...rest } = said.peek();
      said.value = rest;
    },
  };
}
