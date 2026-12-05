// A release's own page, over its form: where it stands, how far its cards have come ("8 of 11 done, 3 in review"),
// and its cards under the column each is in, each pressed to open it on its board; and, until it is out, Mark
// released, which asks the day it went out (today, unless changed) and the git tag it went out as, if any, and writes
// the three in one change. What is counted is the board read once and read again as a card of it changes
// (`board.item.*`); what a release is and how its cards are counted is `releasing.ts`.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Board } from '../api.ts';
import { worn } from '../clock.ts';
import { coalesce } from '../events.ts';
import { todayIn } from '../filtering.ts';
import { markedReleased, releaseCards, releaseSaid, stateSaid } from '../releasing.ts';
import { attempt } from '../store.ts';
import type { Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { openNamed } from './relation.tsx';
import { DayPick } from './daypick.tsx';

export function ReleaseCards({ project, row: opened }: { project: string; row: Row }) {
  // The form is of the release as it was opened; where it stands is followed, so that marked released it says so.
  const [row, setRow] = useState(opened);
  useEvents(['record.updated'], (event) => event.data?.id === opened.id && void api.record(opened.id).then(setRow, () => undefined), [opened.id]);
  const [board, setBoard] = useState<Board | null>(null);
  const read = useMemo(() => coalesce(() => void api.board(project).then(setBoard, () => setBoard(null)), 60), [project]);
  useEffect(read, [read]);
  useEvents(['board.item.*'], (event) => event.data?.project === project && read(), [project, read]);
  const [marking, setMarking] = useState(false);
  const [day, setDay] = useState(() => todayIn(Date.now(), worn.value.zone));
  const [tag, setTag] = useState('');
  const columns = board?.columns ?? [];
  const cards = (board?.items ?? []).map((item) => ({ id: item.id, title: item.title, status: item.status, more: item.more }));
  const by = releaseCards(row.id, cards, columns);
  const said = releaseSaid(by, columns);
  const state = typeof row.data.state === 'string' ? row.data.state : 'planned';
  const out = typeof row.data.released === 'string' && row.data.released !== '' ? row.data.released : null;
  const went = typeof row.data.tag === 'string' && row.data.tag !== '' ? row.data.tag : null;
  const mark = async () => {
    const now = await attempt(() => api.setRecord(row.id, markedReleased(day, tag)));
    if (now === undefined) return;
    setRow(now);
    setMarking(false);
  };
  return (
    <section class="release-cards" aria-label="Its cards">
      <div class="row">
        <span class="badge plain release-state" data-state={state}>
          {stateSaid(state)}
        </span>
        {state === 'released' && (out || went) && (
          <span class="faint release-out">
            {out && `Released ${out}`}
            {out && went && ' as '}
            {went && <code>{went}</code>}
          </span>
        )}
        <span class="grow" />
        {state !== 'released' && !marking && (
          <button type="button" class="release-mark" onClick={() => setMarking(true)}>
            Mark released
          </button>
        )}
      </div>
      {marking && (
        <div class="release-marking row" role="group" aria-label="Mark released">
          <label>
            Released on
            <DayPick value={day} label="Released on" onChange={(next) => setDay(next ?? '')} />
          </label>
          <label>
            Git tag
            <input type="text" value={tag} placeholder="Optional, such as v0.3.0" onInput={(event) => setTag(event.currentTarget.value)} />
          </label>
          <span class="grow" />
          <button type="button" class="ghost" onClick={() => setMarking(false)}>
            Cancel
          </button>
          <button type="button" class="primary" disabled={day === ''} onClick={() => void mark()}>
            Mark released
          </button>
        </div>
      )}
      <h3 class="form-band">Cards</h3>
      {board === null ? (
        <p class="faint">Reading the board</p>
      ) : by.length === 0 ? (
        <p class="faint release-none">No card goes out in it yet. Choose it as a card's Release to add one.</p>
      ) : (
        <>
          <p class="release-said">{said}</p>
          {by.map((one) => (
            <div key={one.column} class="release-column" data-column={one.column}>
              <span class="faint">
                {one.column} · {one.cards.length}
              </span>
              <ul>
                {one.cards.map((card) => (
                  <li key={card.id}>
                    <button type="button" class="link" data-card={card.id} onClick={() => openNamed(project, 'board', card.id)}>
                      <span class="id">{card.id}</span> {card.title}
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </>
      )}
    </section>
  );
}
