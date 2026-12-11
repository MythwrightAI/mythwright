// The row a link is, at the top of the drawer it is read beside its page in (card 1048): where the link is word for
// word a text of a row of a table of the page's project that the reader may read, that row's fields, shown and set as
// a document's properties are (`DocProps`), as Notion's side peek shows a database page's. Nothing where the link is
// no row's. Where it is several rows', only that it is, each opened from here, and none of their fields set from here.
// Read once, and again as a row of the project is added, changed or taken away: drawn again where that makes it other
// rows, or one of them was written since. Its properties are opened and closed by Properties in the drawer's head (card
// 1214, `LinkedProperties`), closed until this browser opens them (card 1212), for the page under it to be read as in a
// tab, and stay as the reader left them for the next link opened, in this browser.

import { signal } from '@preact/signals';
import { useEffect, useRef, useState } from 'preact/hooks';
import { linkedRows, linkedShown, otherRows, severalSaid, shownFields } from '../linkedrows.ts';
import type { LinkedRows } from '../linkedrows.ts';
import { collections, refreshCollections } from '../store.ts';
import { againAfter } from '../tablesread.ts';
import { tableCalled } from '../called.ts';
import { titleField } from '../table.ts';
import { rowTitle } from '../newest.ts';
import { useEvents } from '../ui.tsx';
import { coalesce } from '../events.ts';
import { DocProps } from './docprops.tsx';
import { openRow } from './records.tsx';

/** Where whether a link's row's properties are folded away is kept, in this browser: '1' folded, '0' shown. */
const FOLDED = 'client.linked.folded';

/** Whether a link's row's properties are folded away: so until this browser has shown them (card 1212). */
const folded = signal<boolean>(((): boolean => {
  try {
    return typeof localStorage === 'undefined' || localStorage.getItem(FOLDED) !== '0';
  } catch {
    return true;
  }
})());

/** Folds them away, or shows them again, and keeps that either way. */
function fold(now: boolean): void {
  folded.value = now;
  try {
    localStorage.setItem(FOLDED, now ? '1' : '0');
  } catch {
    /* not remembered */
  }
}

/** What was last read of the link in the drawer, for its head's Properties (card 1214) to say: by page and link. */
const lastRead = signal<{ key: string; found: LinkedRows | null } | null>(null);
const keyOf = (page: string, url: string) => `${page}\n${url}`;

/** The one row a link is, its table and the fields shown of it, where it is one row's of a table drawn here; else null. */
function oneRow(found: LinkedRows | null) {
  const project = found?.project ?? null;
  if (!found || !project || linkedShown(found) !== 'one') return null;
  const one = found.rows[0]!;
  const table = (collections.value[project] ?? []).find((each) => each.name === one.table);
  if (!table) return null;
  const title = titleField(table.fields)?.name ?? null;
  const keep = new Set(shownFields(table.fields, one, title).map((field) => field.name));
  return { project, one, table, keep };
}

/**
 * Properties, in the drawer's head beside Open in browser (card 1214): only where the link is one row's of a table with
 * fields to show, saying how many and naming the table in its tip; pressed, the row's properties open under the head,
 * pressed again they close.
 */
export function LinkedProperties({ url, page }: { url: string; page: string }) {
  const read = lastRead.value;
  const row = oneRow(read?.key === keyOf(page, url) ? read.found : null);
  if (!row || row.keep.size === 0) return null;
  const open = !folded.value;
  return (
    <button
      type="button"
      class={open ? 'ghost linked-fold on' : 'ghost linked-fold'}
      aria-expanded={open}
      title={`${open ? 'Hide' : 'Show'} the properties of its row of ${tableCalled(row.table)}`}
      onClick={() => fold(open)}
    >
      Properties · {row.keep.size}
    </button>
  );
}

/** What the reads of one link's rows share while it is open: whether it is gone, how many failed in a row, and the one asked again. */
interface Reading {
  gone: boolean;
  failed: number;
  again?: ReturnType<typeof setTimeout>;
}

export function LinkedRow({ url, page }: { url: string; page: string }) {
  const [found, setFound] = useState<LinkedRows | null>(null);
  // A read the browser dropped (twice, as the network changed, `sent.ts`) is asked again a few times, as a project's tables
  // are (`tablesread.ts`), then at the next row written or the stream coming back, and what was shown stays meanwhile:
  // before, one dropped left the drawer with no row until a row of the project was written (card 1248). Nothing is asked
  // for a link no longer open (a read coalesced as it was put away), and nothing that comes for one is drawn.
  const reading = useRef<Reading>({ gone: false, failed: 0 });
  const read = () => {
    const at = reading.current;
    if (at.gone) return;
    clearTimeout(at.again);
    void linkedRows(page, url).then(
      (now) => {
        if (at.gone) return;
        at.failed = 0;
        setFound((was) => (otherRows(was, now) ? now : was));
      },
      () => {
        if (at.gone) return;
        at.failed += 1;
        const wait = againAfter(at.failed);
        if (wait !== null) at.again = setTimeout(() => latest.current(), wait);
      },
    );
  };
  useEffect(() => {
    const at: Reading = (reading.current = { gone: false, failed: 0 });
    read();
    return () => {
      at.gone = true;
      clearTimeout(at.again);
    };
  }, [page, url]);
  // Said to the drawer's head, whose Properties is drawn from it.
  useEffect(() => {
    lastRead.value = { key: keyOf(page, url), found };
  }, [page, url, found]);
  // Several told at once (a pipeline writing rows) are one reading.
  const latest = useRef(read);
  latest.current = read;
  const [again] = useState(() => coalesce(() => latest.current(), 150));
  const project = found?.project ?? null;
  useEffect(() => {
    if (project && !(project in collections.value)) void refreshCollections(project);
  }, [project]);
  // Unread, any row written asks again, as does the stream coming back (what was written meanwhile was not heard).
  useEvents(
    ['record.created', 'record.updated', 'record.deleted', 'record.restored'],
    (event) => (reading.current.failed > 0 || (project !== null && event.data?.project === project)) && again(),
    [project, page, url],
    () => again(),
  );
  const shown = linkedShown(found);
  if (!found || !project || shown === 'none') return null;
  if (shown === 'several') {
    const tables = collections.value[project] ?? [];
    return (
      <section class="linked-row linked-several" aria-label="Rows this link is">
        <p class="faint">{severalSaid(found)}</p>
        <ul>
          {found.rows.map((one) => {
            const table = tables.find((each) => each.name === one.table);
            return (
              <li key={`${one.table}:${one.row.id}`}>
                <button type="button" class="ghost linked-open" onClick={() => openRow(project, one.table, one.row)}>
                  {table ? rowTitle(table, one.row) : one.row.id}
                </button>
                <span class="faint"> in {table ? tableCalled(table) : one.table}</span>
              </li>
            );
          })}
        </ul>
      </section>
    );
  }
  const row = oneRow(found);
  // Nothing over the page until Properties is pressed in the head (card 1214).
  if (!row || row.keep.size === 0 || folded.value) return null;
  const { one, table, keep } = row;
  return (
    <section class="linked-row" aria-label={`Row of ${tableCalled(table)}`}>
      <div class="linked-head">
        <span class="faint">{tableCalled(table)}</span>
        <button type="button" class="ghost linked-open" title="Open the row" onClick={() => openRow(project, one.table, one.row)}>
          {/* Held in a part of its own, as only a part's words are cut with an ellipsis where the button is too narrow. */}
          <span class="truncate">{rowTitle(table, one.row)}</span>
        </button>
      </div>
      <div class="topic-details">
        <dl class="topic-details-list">
          {/* By the row alone: drawn anew each time the row was written (its time in the key), what was being written in
              one of its properties went with it, the reader's own last change coming back as they typed the next. The
              properties read the row again as it is written (`DocProps`). */}
          <DocProps key={one.row.id} project={project} library={table} record={one.row.id} dirty={false} only={(field) => keep.has(field.name)} row="row" />
        </dl>
      </div>
    </section>
  );
}
