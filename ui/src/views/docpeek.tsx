// A library's document peeked at in the drawer beside its library, as Notion's side peek has it (card 872, the owner:
// "can we make this open a drawer? by default for page types? with an option on the drawer to open in new tab?").
//
// A row pressed (its line, or its Open) opens the document itself in the drawer: its page, written in place there,
// its title in its path, its properties over its text (`peekprops.tsx`), the library staying beside it. The drawer's
// head offers Open in new tab, and Ctrl or Cmd, or the middle button, on a row's Open opens the tab at once. While it is
// open, another row pressed, or the arrows up and down where nothing that is written in has the keyboard, take it to
// that row, in the order the library shows them. A row of any other table keeps its form in the drawer as before. On a
// phone, where the drawer has the whole screen, the document is opened as its page.

import { useEffect } from 'preact/hooks';
import { api } from '../api.ts';
import { goneBy } from '../drawerkept.ts';
import { fileOf, titleOf } from '../library.ts';
import type { Kept } from '../library.ts';
import { phone } from '../phone.ts';
import { drawer, openTab } from '../store.ts';
import type { Drawer } from '../store.ts';
import type { Row } from '../table.ts';
import { Part } from './returned.tsx';
import { DocumentPage } from './topicpage.tsx';
import { useAwayRef } from '../away.ts';

/** The drawers that are a document peeked at, by the library and row each is of. */
const peeks = new WeakMap<Drawer, { project: string; library: string; record: string }>();

/** The document the drawer `now` peeks at, where it is one. */
export function peekOf(now: Drawer | null): { project: string; library: string; record: string } | null {
  return now ? (peeks.get(now) ?? null) : null;
}

/** Opens a library's row: peeked at in the drawer, or in a tab of its own where that is asked (`apart`). */
export function openDocument(project: string, library: Kept, row: Row, apart = false): void {
  const path = fileOf(library, row);
  // On a phone the drawer would have the whole screen: the page itself is opened, with its own drawer.
  if (apart || phone.value) return void openTab({ kind: 'file', project, path });
  const made: Drawer = {
    title: titleOf(row),
    untitled: true,
    page: { tab: { kind: 'file', project, path } },
    // Each document keeps what its page keeps apart from the one before it in the same drawer.
    body: () => (
      <Part name={`peek:${row.id}`}>
        <div class="doc-peek">
          <DocumentPage key={row.id} project={project} path={path} record={row.id} peek />
        </div>
      </Part>
    ),
    gone: goneBy(() => api.record(row.id)),
  };
  peeks.set(made, { project, library: library.name, record: row.id });
  drawer.value = made;
}

/** Where the keyboard is somewhere a key is written into, or chosen among, and an arrow is its own. */
const takesArrows = (at: EventTarget | null): boolean =>
  at instanceof Element && at.closest('input, textarea, select, [contenteditable="true"], [role="menu"], [role="listbox"], [role="grid"], table.grid, .drawer') !== null;

/**
 * While a document of this library is peeked at, the arrows up and down take the drawer to the row before or after it,
 * in the order the library shows its rows (`within`, each row marked `data-row`): a table's own arrows move from cell to
 * cell, and the drawer follows the row the keyboard comes to.
 */
export function usePeekKeys(project: string, library: Kept | undefined, rows: Row[] | null, within: () => Element | null): void {
  const awayRef = useAwayRef();
  useEffect(() => {
    if (!library || !rows) return;
    const peeked = () => {
      const now = peekOf(drawer.peek());
      return now && now.project === project && now.library === library.name ? now.record : null;
    };
    const go = (id: string | null | undefined) => {
      const row = id ? rows.find((one) => one.id === id) : undefined;
      if (row && row.id !== peeked()) openDocument(project, library, row);
    };
    const onKey = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      if ((event.key !== 'ArrowDown' && event.key !== 'ArrowUp') || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      const at = peeked();
      if (!at || takesArrows(event.target)) return;
      const lines = [...(within()?.querySelectorAll<HTMLElement>('[data-row]') ?? [])];
      const now = lines.findIndex((one) => one.dataset.row === at);
      const next = lines[now + (event.key === 'ArrowDown' ? 1 : -1)];
      if (now < 0 || !next) return;
      event.preventDefault();
      (next.querySelector<HTMLElement>('button, [tabindex]') ?? next).focus({ preventScroll: true });
      next.scrollIntoView({ block: 'nearest' });
      go(next.dataset.row);
    };
    // A table's own arrows take the keyboard from row to row: the drawer goes with it.
    const onFocus = (event: FocusEvent) => {
      if (!peeked() || !(event.target instanceof Element)) return;
      const row = event.target.closest<HTMLElement>('table.grid [data-row]');
      if (row && within()?.contains(row)) go(row.dataset.row);
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('focusin', onFocus);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('focusin', onFocus);
    };
  }, [project, library?.name, rows]);
}
