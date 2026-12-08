// What a row's Open names, peeked at in the drawer, as a library's documents are (card 872, `docpeek.tsx`; card 1103,
// the owner: "when we have an open button like this it should default open a drawer instead of going to a new page").
//
// A process's Open in Activity's Processes (and on a project's Pipelines page), and a run of Recent runs pressed, open
// its page in the drawer: the page itself, Activity staying the tab, the drawer's head offering Open in new tab. Ctrl
// or Cmd, or the middle button, open it in a tab at once, as it opened before (`placeFrom`: in a table's place where
// that is where it was pressed, else a tab of its own). On a phone, where the drawer would have the whole screen, it is
// opened as its page. While one is peeked at, Down and Up where nothing written in has the keyboard take the drawer to
// the row after or before, in the order the table shows them.

import { useEffect } from 'preact/hooks';
import { useAwayRef } from '../away.ts';
import { phone } from '../phone.ts';
import { drawer } from '../store.ts';
import type { Drawer } from '../store.ts';
import type { Tab } from '../tab.ts';
import { InstanceView } from './instance.tsx';
import { PipelineRun } from './pipelinerun.tsx';
import { Part } from './returned.tsx';
import { placeFrom } from './sametab.tsx';

/** What can be peeked at so: a process, or a run. */
type Peekable = Extract<Tab, { kind: 'instance' } | { kind: 'run' }>;

/** The drawers that are a row's page peeked at, by what each is of. */
const peeks = new WeakMap<Drawer, Peekable>();

/** What the drawer `now` peeks at, where it is a row's page. */
export function rowPeekOf(now: Drawer | null): Peekable | null {
  return now ? (peeks.get(now) ?? null) : null;
}

/**
 * Opens what a row names: peeked at in the drawer, or as it always opened where that is asked (`apart`: Ctrl or Cmd, or
 * the middle button) or there is no room for the drawer beside the page (a phone).
 */
export function peekRow(tab: Peekable, title: string, apart = false): void {
  if (apart || phone.value) return placeFrom(tab);
  const made: Drawer = {
    title,
    // Its page says its own name at its top.
    untitled: true,
    page: { tab },
    body: () => (
      <Part name={`peek:${tab.kind}:${tab.id}`}>
        {tab.kind === 'instance' ? (
          <div class="process-peek">
            <InstanceView key={tab.id} id={tab.id} />
          </div>
        ) : (
          <div class="run-peek">
            <PipelineRun key={tab.id} id={tab.id} />
          </div>
        )}
      </Part>
    ),
  };
  peeks.set(made, tab);
  drawer.value = made;
}

/** Where the keyboard is somewhere a key is written into, or chosen among, and an arrow is its own. */
const takesArrows = (at: EventTarget | null): boolean =>
  at instanceof Element && at.closest('input, textarea, select, [contenteditable="true"], [role="menu"], [role="listbox"], .drawer') !== null;

/**
 * While a row of `kind` within `within` (each row marked `data-row`, or `data-run`) is peeked at, Down and Up take the
 * drawer to the row after or before it (`open`, handed the id of the row come to).
 */
export function useRowPeekKeys(kind: Peekable['kind'], within: () => Element | null, open: (id: string) => void): void {
  const awayRef = useAwayRef();
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      // A table that moves its own keyboard from cell to cell has answered it: the drawer follows that (`onFocus`).
      if (awayRef.current || event.defaultPrevented) return;
      if ((event.key !== 'ArrowDown' && event.key !== 'ArrowUp') || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      const now = rowPeekOf(drawer.peek());
      if (!now || now.kind !== kind || takesArrows(event.target)) return;
      const lines = [...(within()?.querySelectorAll<HTMLElement>('[data-row], [data-run]') ?? [])];
      const at = lines.findIndex((one) => (one.dataset.row ?? one.dataset.run) === now.id);
      const next = lines[at + (event.key === 'ArrowDown' ? 1 : -1)];
      if (at < 0 || !next) return;
      event.preventDefault();
      // The keyboard goes with it, to what opens the row, so that the next press goes on from there.
      (next.querySelector<HTMLElement>('.cell-opens, button, [tabindex]') ?? next).focus({ preventScroll: true });
      next.scrollIntoView({ block: 'nearest' });
      open(next.dataset.row ?? next.dataset.run ?? '');
    };
    // A table's own arrows take the keyboard from row to row: the drawer goes with it.
    const onFocus = (event: FocusEvent) => {
      const now = rowPeekOf(drawer.peek());
      if (!now || now.kind !== kind || !(event.target instanceof Element)) return;
      const row = event.target.closest<HTMLElement>('[data-row], [data-run]');
      const id = row && (row.dataset.row ?? row.dataset.run);
      if (id && id !== now.id && within()?.contains(row)) open(id);
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('focusin', onFocus);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('focusin', onFocus);
    };
  }, [kind, open]);
}
