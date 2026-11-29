// The board's kinds of card, changed from its gear as its columns are: each kind by its name, which is written
// over where it stands, the colour it is drawn in, and Remove (to the Trash, where it can be given back); a kind
// added by its name; and over them, the lines that offer what ships (`offers` in `kinds.ts`): a kind this version
// adds, or one the board was given and took away, taken with one press, or not offered again. The kinds are rows of
// the table beside the board, so what is changed here is what its settings file and its own table say.

import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { KIND_COLOURS, kindOf, offers } from '../kinds.ts';
import type { Offered } from '../kinds.ts';
import { kindAdded, kindsDeclined, kindsOf, kindsTaken } from '../kindsapi.ts';
import type { Kinds } from '../kindsapi.ts';
import { Modal, useEvents } from '../ui.tsx';
import type { Row } from '../table.ts';

/** What is offered, read with the kinds: for the gear's line, which says how many there are and that some are offered. */
export function useKinds(project: string, kept: boolean): Kinds | null {
  const [kinds, setKinds] = useState<Kinds | null>(null);
  const read = () => void (kept ? kindsOf(project).then(setKinds, () => setKinds(null)) : setKinds(null));
  useEffect(read, [project, kept]);
  useEvents(['record.created', 'record.updated', 'record.removed', 'record.restored'], (event) => kept && event.data?.project === project && event.data?.collection === 'kinds' && read(), [project, kept]);
  return kinds;
}

/** The dialog. */
export function KindSet({ project, onClose }: { project: string; onClose: () => void }) {
  const [kinds, setKinds] = useState<Row[] | null>(null);
  const [offered, setOffered] = useState<Offered | null>(null);
  const [name, setName] = useState('');
  const [error, setError] = useState('');
  const took = (read: Kinds) => {
    setKinds(read.kinds);
    setOffered(read.offered);
  };
  useEffect(() => void kindsOf(project).then(took, (err) => setError(err instanceof Error ? err.message : String(err))), [project]);
  const doing = async (asked: () => Promise<unknown>) => {
    setError('');
    try {
      await asked();
      took(await kindsOf(project));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };
  const add = async () => {
    const said = name.trim();
    if (!said) return;
    await doing(() => kindAdded(project, said));
    setName('');
  };
  return (
    <Modal onClose={onClose}>
      <h2>The board's kinds</h2>
      <p class="faint">What a card may be. A card has one kind or none, chosen in its form; nothing is done differently for any kind.</p>
      {offers(offered).map((offer) => (
        <div key={offer.says} class="row kind-offer" data-offer={offer.takes.join(' ')}>
          <span class="grow">{offer.says}</span>
          <button type="button" class="primary" onClick={() => void doing(() => kindsTaken(project, offer.takes))}>
            {offer.press}
          </button>
          <button type="button" class="ghost" title="It is not offered again; a kind is still added by its name below." onClick={() => void doing(() => kindsDeclined(project, offer.takes))}>
            No thanks
          </button>
        </div>
      ))}
      {kinds === null ? (
        <p class="faint">Reading the kinds</p>
      ) : (
        <ul class="kind-list" aria-label="Kinds">
          {kinds.length === 0 && <li class="faint">The board has no kinds yet.</li>}
          {kinds.map((row) => {
            const kind = kindOf(row);
            return (
              <li key={row.id} data-kind={row.id}>
                <span class={`tag tag-${kind.tag} tag-small`} aria-hidden="true">
                  {' '}
                </span>
                <input
                  class="grow"
                  aria-label={`What ${kind.title} is called`}
                  defaultValue={kind.title}
                  onChange={(event) => {
                    const title = event.currentTarget.value.trim();
                    if (title && title !== kind.title) void doing(() => api.setRecord(row.id, { title }));
                  }}
                />
                <select aria-label={`The colour of ${kind.title}`} value={typeof row.data.colour === 'string' ? row.data.colour : ''} onChange={(event) => void doing(() => api.setRecord(row.id, { colour: event.currentTarget.value || null }))}>
                  <option value="">its own</option>
                  {KIND_COLOURS.map((one) => (
                    <option key={one} value={one}>
                      {one}
                    </option>
                  ))}
                </select>
                <button type="button" class="ghost" onClick={() => void doing(() => api.removeRecord(row.id))}>
                  Remove
                </button>
              </li>
            );
          })}
        </ul>
      )}
      <form
        class="row"
        onSubmit={(event) => {
          event.preventDefault();
          void add();
        }}
      >
        <input class="grow" aria-label="A kind to add" placeholder="Add a kind: Epic, Spike…" value={name} onInput={(event) => setName(event.currentTarget.value)} />
        <button type="submit" disabled={name.trim() === ''}>
          Add
        </button>
      </form>
      {error && <p class="error-text">{error}</p>}
      <div class="row">
        <span class="grow" />
        <button type="button" onClick={onClose}>
          Done
        </button>
      </div>
    </Modal>
  );
}
