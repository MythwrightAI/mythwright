// What every row has and nobody writes (`stamps.ts`), where a page draws
// it: the line that offers a view made before it could say them, quiet
// lines on a card's face, and the lines under Details in a row's or a
// card's form. Times are how long ago in the reader's words, and exactly
// when on pointing at them, in their zone, as the history's are.

import type { Change, Field, Row } from '../table.ts';
import { AT_FIRST, exactly, line, since, stampsOf, STAMPS, valueOf, whoSaid } from '../stamps.ts';
import type { Person } from './table.tsx';
import { signal } from '@preact/signals';
import { api } from '../api.ts';
import { me } from '../store.ts';

/** Whether a column of a table with these fields is one of the four. */
export function isStamped(name: string, fields: Field[]): boolean {
  return stampsOf(fields).some((stamp) => stamp.name === name);
}

/** What a view made before it could say them is offered, once: shown, or not, and either way remembered. */
export interface StampsOffer {
  says: string;
  onYes: () => void;
  onNo: () => void;
}

/** The offer to a view of the table `save` saves views of, its rows called `what`: `Show when cards were made and last edited?`. */
export function stampsOffer(save: (change: Change) => unknown, what: string): StampsOffer {
  return {
    says: `Show when ${what} were made and last edited?`,
    onYes: () => void save((view) => ({ name: view.name, kind: view.kind, stamps: AT_FIRST })),
    onNo: () => void save((view) => ({ name: view.name, kind: view.kind, stamps: [] })),
  };
}

/** The offer, as a line of a view's layout panel. */
export function OfferLine({ offer }: { offer: StampsOffer }) {
  return (
    <div class="layout-offer" role="group" aria-label="Offered">
      <span class="grow">{offer.says}</span>
      <button type="button" class="primary" onClick={offer.onYes}>
        Show
      </button>
      <button type="button" class="ghost" onClick={offer.onNo}>
        No thanks
      </button>
    </div>
  );
}

/** The names of the factory's accounts, by actor, read once for whoever may read them; nothing for whoever may not. */
const accounts = signal<Record<string, string>>({});
let asked = false;
function readAccounts(): void {
  if (asked) return;
  asked = true;
  api.accounts().then(
    (read) => (accounts.value = Object.fromEntries(read.accounts.map((one) => [`user:${one.id}`, one.name]))),
    () => undefined,
  );
}

/** Somebody as one of the four names them: an agent by its name, a person by their account's, else as `stamps.ts` says. */
export function namer(people: Person[]): (actor: string) => string {
  readAccounts();
  const own = me.value;
  return (actor) => people.find((one) => one.value === actor)?.name ?? (own?.actor === actor ? own.account?.name : undefined) ?? accounts.value[actor] ?? whoSaid(actor);
}

/** The quiet lines on a card's face for what its view shows of the four: `Updated 2h ago`, `Created by Ada`. */
export function CardStamps({ row, shown, people }: { row: Row; shown: Field[]; people: Person[] }) {
  const named = namer(people);
  const lines = shown.flatMap((stamp) => {
    const value = valueOf(row, stamp);
    const words = line(stamp, value, named);
    return words ? [{ stamp, value, words }] : [];
  });
  if (lines.length === 0) return null;
  return (
    <span class="card-stamps faint">
      {lines.map(({ stamp, value, words }) =>
        stamp.kind === 'time' ? (
          <time key={stamp.name} class="card-stamp" data-stamp={stamp.name} dateTime={new Date(Number(value)).toISOString()} title={exactly(Number(value))}>
            {words}
          </time>
        ) : (
          <span key={stamp.name} class="card-stamp" data-stamp={stamp.name}>
            {words}
          </span>
        ),
      )}
    </span>
  );
}

/** The four under Details in a row's or a card's form: each a line, read and never written. */
export function StampsDetails({ row, fields, people }: { row: Row; fields: Field[]; people: Person[] }) {
  const named = namer(people);
  const lines = stampsOf(fields).length === STAMPS.length ? STAMPS : stampsOf(fields);
  return (
    <dl class="stamps-details" aria-label="When it was made and last edited">
      {lines.map((stamp) => {
        const value = valueOf(row, stamp);
        if (value === null || value === undefined || value === '') return null;
        return (
          <div key={stamp.name} class="stamps-line" data-stamp={stamp.name}>
            <dt class="faint">{stamp.label_chosen}</dt>
            <dd>{stamp.kind === 'time' ? <time title={exactly(Number(value))}>{since(Number(value))}</time> : named(String(value))}</dd>
          </div>
        );
      })}
    </dl>
  );
}
