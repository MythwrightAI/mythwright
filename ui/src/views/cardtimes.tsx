// How long a card took (`cardtimes.ts`): on the card, under its path in its Stages tab, from what its path was read
// with; and for every card of a board, a section of the board's Analytics laid out by the one table view
// (`cardrows.ts`; `GET /api/board/{project}/times`, a window of its cards at a time until every card is read), read
// once and again as a line of the board's history is written, never on a timer. A card there opens in the drawer.
// Counted, never scored.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { isOurs } from '../analytics.ts';
import { called } from '../cardpath.ts';
import { barsOf, inColumn, inColumns, summary } from '../cardtimes.ts';
import { CARD_TIMES_LIST, CARD_WIDTHS, cardFields, cardRows } from '../cardrows.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import type { CardTimes, Times } from '../cardtimes.ts';
import { dateIn, worn } from '../clock.ts';
import { coalesce } from '../events.ts';
import { todayIn } from '../filtering.ts';
import { Empty, useEvents } from '../ui.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';

/** A day as the reader's clock says it. */
const day = (ms: number) => dateIn(ms, worn.value.zone);

/** A card's times, under its path: what they come to in words, and how long in each column, each with a bar as long as that against the longest. */
export function CardTimesPart({ times, columns, status }: { times: Times | null | undefined; columns: string[]; status: string }) {
  if (!times) return null;
  const now = Date.now();
  const rows = times.came === 'unread' ? [] : inColumns(times, columns, status, now);
  const bars = barsOf(rows);
  return (
    <section class="card-times" aria-label="Times">
      <h3>Times</h3>
      {summary(times, now, day).map((line) => (
        <p key={line} class="faint card-times-said">
          {line}
        </p>
      ))}
      {rows.length > 0 && (
        <table class="card-times-columns">
          <tbody>
            {rows.map((row, at) => (
              <tr key={row.column} data-column={row.column} class={row.here ? 'here' : undefined}>
                <th scope="row">{called(row.column)}</th>
                <td class="card-times-cell" aria-hidden="true">
                  <span class="card-times-track">
                    <span class="card-times-bar" style={{ width: `${(bars[at] ?? 0) * 100}%` }} />
                  </span>
                </td>
                <td class="num">
                  {inColumn(row.ms)}
                  {row.here && <span class="faint"> so far</span>}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

interface Read {
  columns: string[];
  cards: CardTimes[];
  after: string | null;
}

/** The most windows of a board's cards read for its times: 5,000 cards, a hundred a window. */
const WINDOWS = 50;

/**
 * The times of every card of `project`'s board, as a section of the board's Analytics: one table (`cardrows.ts`),
 * laid out, filtered, sorted, gathered and saved under names as any table is, its views kept in this browser
 * (`listviews.ts`). Every card is read, a window at a time, the rows drawn as each window comes; a card pressed opens
 * with `open`.
 */
export function BoardTimes({ project, open }: { project: string; open: (id: string) => void }) {
  const [read, setRead] = useState<Read | null>(null);
  // Whether every window was read, or reading stopped at the most there are (`WINDOWS`) with more of the board left.
  const [whole, setWhole] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const asked = useRef(0);
  const shown = useRef(false);
  const at = (after: string | null) => `/board/${encodeURIComponent(project)}/times${after ? `?after=${encodeURIComponent(after)}` : ''}`;
  const readAll = useMemo(
    () =>
      coalesce(() => {
        const mine = (asked.current += 1);
        void (async () => {
          let got: Read | null = null;
          for (let n = 0; n < WINDOWS && (!got || got.after); n += 1) {
            const next: Read = await call<Read>('GET', at(got?.after ?? null));
            if (mine !== asked.current) return;
            got = got ? { ...next, cards: [...got.cards, ...next.cards] } : next;
            // Drawn as each window comes where nothing is drawn yet; read again, what was drawn stays until the new is whole.
            if (!shown.current || !got.after) setRead(got);
          }
          shown.current = true;
          setWhole(!got?.after);
        })().catch((error: unknown) => mine === asked.current && setFailed(error instanceof Error ? error.message : String(error)));
      }, 400),
    [project],
  );
  useEffect(readAll, [readAll]);
  useEvents(['collection.history'], (event) => isOurs(event, project, 'board') && readAll(), [project, readAll]);
  const columns = read?.columns ?? [];
  const fields = useMemo(() => cardFields(columns), [columns.join('\n')]);
  const rows = useMemo(() => (read ? cardRows(read.cards, read.columns, Date.now(), (ms) => todayIn(ms, worn.value.zone)) : []), [read]);
  const table = useMemo(() => listTable(project, CARD_TIMES_LIST, fields, { name: 'All cards', kind: 'table', widths: CARD_WIDTHS }), [project, fields]);
  const views = useViews(project, table, CARD_TIMES_LIST, 'table', KEPT_HERE);
  return (
    <section class="panel analytics-times" aria-label="Card times">
      <div class="view-head analytics-list-head">
        <h2 class="grow">
          Card times <span class="muted analytics-head-said">from each card's history, counted, never scored</span>
        </h2>
        {read && read.cards.length > 0 && <ViewsHead views={views} rows={rows} what="card" />}
      </div>
      {failed && <p class="muted analytics-pad">{failed}</p>}
      {!read && !failed && <p class="muted analytics-pad">Reading…</p>}
      {read && read.cards.length === 0 && <Empty title="The board has no cards yet" />}
      {read?.after && (
        <p class="faint analytics-pad" role="status">
          {whole ? `The first ${read.cards.length.toLocaleString()} of the board's cards, by their numbers.` : `${read.cards.length.toLocaleString()} cards read, reading the rest…`}
        </p>
      )}
      {read && read.cards.length > 0 && (
        <div class="table-body analytics-list">
          <Laid views={views} fields={fields} rows={rows} people={[]} what="card" byHand={false} onOpen={(row) => open(row.id)} />
        </div>
      )}
    </section>
  );
}
