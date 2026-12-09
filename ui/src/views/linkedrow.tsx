// The row a link is, at the top of the drawer it is read beside its page in (card 1048): where the link is word for
// word a text of a row of a table of the page's project that the reader may read, that row's fields, shown and set as
// a document's properties are (`DocProps`), as Notion's side peek shows a database page's. Nothing where the link is
// no row's. Where it is several rows', only that it is, each opened from here, and none of their fields set from here.
// Read once, and again as a row of the project is added, changed or taken away: drawn again where that makes it other
// rows, or one of them was written since. Its properties fold away under its head (card 1137), for the page under it to
// be read as in a tab, and stay folded for the next link opened, in this browser, until they are shown again.

import { signal } from '@preact/signals';
import { useEffect, useRef, useState } from 'preact/hooks';
import { linkedRows, linkedShown, otherRows, severalSaid, shownFields } from '../linkedrows.ts';
import type { LinkedRows } from '../linkedrows.ts';
import { collections, refreshCollections } from '../store.ts';
import { tableCalled } from '../called.ts';
import { titleField } from '../table.ts';
import { rowTitle } from '../newest.ts';
import { useEvents } from '../ui.tsx';
import { coalesce } from '../events.ts';
import { DocProps } from './docprops.tsx';
import { openRow } from './records.tsx';

/** Where whether a link's row's properties are folded away is kept, in this browser. */
const FOLDED = 'client.linked.folded';

/** Whether a link's row's properties are folded away under its head. */
const folded = signal<boolean>(((): boolean => {
  try {
    return typeof localStorage !== 'undefined' && localStorage.getItem(FOLDED) === '1';
  } catch {
    return false;
  }
})());

/** Folds them away, or shows them again, and keeps that. */
function fold(now: boolean): void {
  folded.value = now;
  try {
    if (now) localStorage.setItem(FOLDED, '1');
    else localStorage.removeItem(FOLDED);
  } catch {
    /* not remembered */
  }
}

export function LinkedRow({ url, page }: { url: string; page: string }) {
  const [found, setFound] = useState<LinkedRows | null>(null);
  const read = () =>
    void linkedRows(page, url).then(
      (now) => setFound((was) => (otherRows(was, now) ? now : was)),
      () => setFound(null),
    );
  useEffect(read, [page, url]);
  // Several told at once (a pipeline writing rows) are one reading.
  const latest = useRef(read);
  latest.current = read;
  const [again] = useState(() => coalesce(() => latest.current(), 150));
  const project = found?.project ?? null;
  useEffect(() => {
    if (project && !(project in collections.value)) void refreshCollections(project);
  }, [project]);
  useEvents(['record.created', 'record.updated', 'record.deleted', 'record.restored'], (event) => project !== null && event.data?.project === project && again(), [project, page, url]);
  const shown = linkedShown(found);
  if (!found || !project || shown === 'none') return null;
  const tables = collections.value[project] ?? [];
  if (shown === 'several') {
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
  const one = found.rows[0]!;
  const table = tables.find((each) => each.name === one.table);
  if (!table) return null;
  const title = titleField(table.fields)?.name ?? null;
  const keep = new Set(shownFields(table.fields, one, title).map((field) => field.name));
  return (
    <section class="linked-row" aria-label={`Row of ${tableCalled(table)}`}>
      <div class="linked-head">
        <span class="faint">{tableCalled(table)}</span>
        <button type="button" class="ghost linked-open" title="Open the row" onClick={() => openRow(project, one.table, one.row)}>
          {/* Held in a part of its own, as only a part's words are cut with an ellipsis where the button is too narrow. */}
          <span class="truncate">{rowTitle(table, one.row)}</span>
        </button>
        {keep.size > 0 && (
          <button type="button" class="ghost linked-fold" aria-expanded={!folded.value} title={folded.value ? 'Show its properties over the page' : 'Fold its properties away, for the page to be read as in a tab'} onClick={() => fold(!folded.value)}>
            {folded.value ? `Show ${keep.size} ${keep.size === 1 ? 'property' : 'properties'}` : 'Hide properties'}
          </button>
        )}
      </div>
      {!folded.value && (
        <div class="topic-details">
          <dl class="topic-details-list">
            {/* By the row alone: drawn anew each time the row was written (its time in the key), what was being written in
                one of its properties went with it, the reader's own last change coming back as they typed the next. The
                properties read the row again as it is written (`DocProps`). */}
            <DocProps key={one.row.id} project={project} library={table} record={one.row.id} dirty={false} only={(field) => keep.has(field.name)} row="row" />
          </dl>
        </div>
      )}
    </section>
  );
}
