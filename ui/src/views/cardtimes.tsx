// How long a card took (`cardtimes.ts`): on the card, under its path in its Stages tab, from what its path was read
// with; and for every card of a board, a section of the board's Analytics (`GET /api/board/{project}/times`, a window
// of its cards at a time, more read on as asked), read once and again as a line of the board's history is written,
// never on a timer. A card there opens in the drawer. Counted, never scored.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { isOurs } from '../analytics.ts';
import { called } from '../cardpath.ts';
import { inColumns, summary, took, tookAll } from '../cardtimes.ts';
import type { CardTimes, Times } from '../cardtimes.ts';
import { dateIn, worn } from '../clock.ts';
import { coalesce } from '../events.ts';
import { Empty, useEvents } from '../ui.tsx';

/** A day as the reader's clock says it. */
const day = (ms: number) => dateIn(ms, worn.value.zone);

/** A card's times, under its path: what they come to in words, and how long in each column. */
export function CardTimesPart({ times, columns, status }: { times: Times | null | undefined; columns: string[]; status: string }) {
  if (!times) return null;
  const now = Date.now();
  const rows = times.came === 'unread' ? [] : inColumns(times, columns, status, now);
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
            {rows.map((row) => (
              <tr key={row.column} data-column={row.column} class={row.here ? 'here' : undefined}>
                <th scope="row">{called(row.column)}</th>
                <td class="num">
                  {took(row.ms)}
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

/** The times of every card of `project`'s board, as a section of the board's Analytics; a card pressed opens with `open`. */
export function BoardTimes({ project, open }: { project: string; open: (id: string) => void }) {
  const [read, setRead] = useState<Read | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const asked = useRef(0);
  const shown = useRef(1);
  const at = (after: string | null) => `/board/${encodeURIComponent(project)}/times${after ? `?after=${encodeURIComponent(after)}` : ''}`;
  const readAll = useMemo(
    () =>
      coalesce(() => {
        const mine = (asked.current += 1);
        // As many windows as were read on, read again from the first.
        const windows = shown.current;
        void (async () => {
          let got: Read | null = null;
          for (let n = 0; n < windows; n += 1) {
            if (got && !got.after) break;
            const next: Read = await call<Read>('GET', at(got?.after ?? null));
            got = got ? { ...next, cards: [...got.cards, ...next.cards] } : next;
          }
          if (mine === asked.current) setRead(got);
        })().catch((error: unknown) => mine === asked.current && setFailed(error instanceof Error ? error.message : String(error)));
      }, 150),
    [project],
  );
  useEffect(readAll, [readAll]);
  useEvents(['collection.history'], (event) => isOurs(event, project, 'board') && readAll(), [project, readAll]);
  const more = () => {
    const after = read?.after;
    if (!after) return;
    shown.current += 1;
    void call<Read>('GET', at(after)).then((next) => setRead((was) => (was ? { ...next, cards: [...was.cards, ...next.cards] } : next)));
  };
  const now = Date.now();
  const columns = (read?.columns ?? []).slice(0, -1);
  return (
    <section class="panel analytics-times" aria-label="Card times">
      <div class="panel-head">
        <h2 class="grow">Card times</h2>
        <span class="muted">from each card's history, counted, never scored</span>
      </div>
      {failed && <p class="muted analytics-pad">{failed}</p>}
      {!read && !failed && <p class="muted analytics-pad">Reading…</p>}
      {read && read.cards.length === 0 && <Empty title="The board has no cards yet" />}
      {read && read.cards.length > 0 && (
        <div class="analytics-wide">
          <table class="analytics-times-table">
            <thead>
              <tr>
                <th>Card</th>
                <th>Added</th>
                <th>Done</th>
                <th class="num">In all</th>
                {columns.map((column) => (
                  <th key={column} class="num">
                    {called(column)}
                  </th>
                ))}
                <th class="num">Sent back</th>
                <th class="num">Rounds</th>
                <th>Worked by</th>
              </tr>
            </thead>
            <tbody>
              {read.cards.map((card) => {
                const spent = card.came === 'unread' ? [] : inColumns(card, read.columns, card.status, now);
                const all = tookAll(card, now);
                return (
                  <tr key={card.card} data-card={card.card}>
                    <td>
                      <button type="button" class="ghost link analytics-times-card" title={card.title || card.card} onClick={() => open(card.card)}>
                        {card.title || card.card}
                      </button>
                    </td>
                    <td>{card.added != null ? day(card.added) : '-'}</td>
                    <td>{card.came === 'done' && card.done != null ? day(card.done) : called(card.status)}</td>
                    <td class="num">{all != null ? took(all) : '-'}</td>
                    {columns.map((column) => {
                      const one = spent.find((each) => each.column === column);
                      return (
                        <td key={column} class={one?.here ? 'num here' : 'num'}>
                          {one ? took(one.ms) : ''}
                        </td>
                      );
                    })}
                    <td class="num">{card.back ?? 0}</td>
                    <td class="num">{card.rounds ?? 0}</td>
                    <td>{(card.worked ?? []).join(', ')}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
      {read?.after && (
        <div class="analytics-pad">
          <button type="button" class="ghost analytics-times-more" onClick={more}>
            Show more
          </button>
        </div>
      )}
    </section>
  );
}
