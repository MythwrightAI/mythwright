// What can be done to the card a told line is about, from the line's page:
// open it on its board, move it to another of its board's columns, give it
// to somebody, and answer on it. Each is what the card's own form does
// (`cardform.tsx`, `cardinputs.tsx`): the columns its board has, whom it
// may be given to (`givable.ts`), and saying something on it as its
// Comments do, naming somebody with `@` (`tagbox.tsx`). A move and a
// giving are made as they are chosen; what is said is said as it is sent.
//
// The board is read for the card where it stands, and read again as the
// daemon says a card of the board changed. Whoever may not change a card
// is offered only to open it; one whose board cannot be read is said so.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Board } from '../api.ts';
import { assignedTo } from '../assigned.ts';
import { coalesce } from '../events.ts';
import { givable } from '../givable.ts';
import { covers } from '../holds.ts';
import { usePeople } from '../peopleknown.ts';
import { placesFor } from '../phone.ts';
import { workspaces } from '../spaces.ts';
import { agents, attempt, me } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { assignedWords } from './assignee.tsx';
import { TagBox } from './tagbox.tsx';

/** Where the box that answers on a card is, for what leads to it to give it the keyboard. */
export const ANSWER_BOX = 'inbox-answer';

/** Gives the box that answers on the card the keyboard, brought into view. */
export function toAnswer(): void {
  const box = document.querySelector<HTMLTextAreaElement>(`.${ANSWER_BOX} textarea`);
  box?.scrollIntoView({ block: 'nearest' });
  box?.focus({ preventScroll: true });
}

export function CardActs({ card, project, onOpen }: { card: string; project: string; onOpen: () => void }) {
  const [board, setBoard] = useState<Board | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const read = useMemo(
    () =>
      coalesce(
        () =>
          void api.board(project).then(
            (got) => {
              setBoard(got);
              setFailed(null);
            },
            (error: unknown) => setFailed(error instanceof Error ? error.message : String(error)),
          ),
        50,
      ),
    [project],
  );
  useEffect(read, [read]);
  useEvents(['board.item.*'], (event) => event.data?.project === project && read(), [project, read]);
  const people = usePeople();
  const [saying, setSaying] = useState('');
  const [said, setSaid] = useState(false);
  const changes = covers(me.value?.principal.scopes ?? [], 'board:write');
  const item = board?.items.find((one) => one.id === card) ?? null;
  const whoIs = (assignee: string) => assignedWords(assignedTo(assignee, agents.value, me.value ? { actor: me.value.actor, name: me.value.account?.name ?? null } : null, people), false);
  const change = async (body: { status?: string; assignee?: string | null }) => {
    if (await attempt(() => api.changeItem(card, body))) read();
  };
  const sayIt = async () => {
    const words = saying.trim();
    if (!words) return;
    if (await attempt(() => api.say(card, words, false))) {
      setSaying('');
      setSaid(true);
    }
  };
  const has = item?.assignee ?? null;
  return (
    <section class="inbox-card-acts" aria-label="The card">
      <div class="inbox-card-row">
        <button type="button" class="inbox-card-open" onClick={onOpen}>
          Open the card
        </button>
        {changes && item && board && (
          <>
            <label class="inbox-card-field">
              <span class="faint">Column</span>
              <select class="narrow" value={item.status} onChange={(event) => void change({ status: event.currentTarget.value })}>
                {placesFor(board.columns, item.status).map((column) => (
                  <option key={column} value={column}>
                    {column}
                  </option>
                ))}
              </select>
            </label>
            <label class="inbox-card-field">
              <span class="faint">Assigned to</span>
              <select class="narrow" value={has ?? ''} onChange={(event) => void change({ assignee: event.currentTarget.value || null })}>
                <option value="">nobody</option>
                {has && !agents.value.some((slot) => `agent:${slot.name}` === has) && <option value={has}>{whoIs(has)}</option>}
                {givable(agents.value, project, workspaces.value, has).map((slot) => (
                  <option key={slot.name} value={`agent:${slot.name}`}>
                    {whoIs(`agent:${slot.name}`)}
                  </option>
                ))}
              </select>
            </label>
          </>
        )}
      </div>
      {failed && <p class="faint inbox-card-failed">The card's board could not be read: {failed}</p>}
      {board && !item && <p class="faint inbox-card-failed">There is no card {card} on the board of {project}. It may have been taken away.</p>}
      {changes && item && (
        <div class={`inbox-card-say ${ANSWER_BOX}`}>
          <TagBox
            among="card"
            rows={3}
            value={saying}
            label="Answer on the card"
            placeholder="Said in the card's Comments. Name somebody with @ and they are told."
            onInput={(text) => {
              setSaying(text);
              setSaid(false);
            }}
          />
          <div class="row">
            {said && (
              <span class="faint inbox-card-said" role="status">
                Said on the card.
              </span>
            )}
            <span class="grow" />
            <button type="button" class="primary" disabled={!saying.trim()} onClick={() => void sayIt()}>
              Answer
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
