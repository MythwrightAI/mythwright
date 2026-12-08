// What a table's page offers for the rows chosen in it (card 1091): a bar
// that says how many, and what can be done to all of them at once, each
// offered only where the reader may do it to every one: delete (into the
// Trash as one thing, given back together by Undo), give each a column's
// value, copy them as text, write them out as a CSV, and open each in the
// drawer one after another. A table kept outside the factory, or whose rows
// what keeps it writes, offers copying and writing out alone.
//
// What deletes or changes is one request to the daemon for all of them
// (`POST …/records/batch`), checked there row by row and refused whole;
// never a request a row. The rows chosen by the head's box are every row
// the view shows, read a window at a time as they are acted on
// (`chosenIds`, `chosenRows`): no more of them is read before.

import { useState } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { toCsv } from '../csv.ts';
import { asText, chosenSaid, count, NONE } from '../rowschosen.ts';
import type { Chosen } from '../rowschosen.ts';
import { rowsApi } from '../rowsapi.ts';
import type { Asked, From } from '../rowsapi.ts';
import { attempt, toast } from '../store.ts';
import { columns, filled, heading, titleField } from '../table.ts';
import type { Field, Named, Row } from '../table.ts';
import { copy } from './pagehead.tsx';
import { FieldInput } from './table.tsx';
import type { Person } from './table.tsx';
import { saveAs } from './tabledetails.tsx';
import { saidDeleted } from './trash.tsx';

/** How many rows one reading of a view hands, the most there is (`windowed::window::MOST`). */
const WINDOW = 200;
/** How many rows are asked about by their ids at once: an address stays short. */
const BY_IDS = 100;

/** Every row of the view `asked` shows, a window at a time, but those `left` out. */
async function everyRow(project: string, name: string, asked: Asked, left: string[]): Promise<Row[]> {
  const rows: Row[] = [];
  let from: From = { start: true };
  for (;;) {
    const read = await rowsApi.window(project, name, { ...asked, from, limit: WINDOW });
    rows.push(...read.rows.filter((row) => !left.includes(row.id)));
    if (!read.after) return rows;
    from = { after: read.after };
  }
}

/** The ids of the rows chosen, in the order the view shows them where every row was chosen. */
export async function chosenIds(project: string, name: string, asked: Asked, chosen: Chosen): Promise<string[]> {
  return chosen.every ? (await everyRow(project, name, asked, chosen.ids)).map((row) => row.id) : chosen.ids;
}

/** The rows chosen, each as the view shows it now; one taken away since is left out. */
export async function chosenRows(project: string, name: string, asked: Asked, chosen: Chosen): Promise<Row[]> {
  if (chosen.every) return everyRow(project, name, asked, chosen.ids);
  const rows: Row[] = [];
  for (let at = 0; at < chosen.ids.length; at += BY_IDS) {
    const seen = await rowsApi.seen(project, name, asked, chosen.ids.slice(at, at + BY_IDS));
    for (const one of seen.rows) if (one.row) rows.push(one.row);
  }
  return rows;
}

/** The columns every chosen row can be given a value of together: none a row's own stamps, a button or what it is known by. */
export function settable(fields: Field[]): Field[] {
  const title = titleField(fields);
  return filled(columns(fields)).filter((field) => field !== title && !field.stamp && field.kind !== 'button');
}

interface Props {
  project: string;
  name: string;
  table: Collection;
  /** What one row is called and several are. */
  words: { one: string; many: string };
  chosen: Chosen;
  /** How many rows the view shows. */
  shown: number;
  /** The view the rows are read as. */
  asked: Asked;
  /** Whether the reader may change and delete them: a table of the factory's own, written by hand, theirs to write. */
  writes: boolean;
  people: Person[];
  named: Named;
  onChoose: (next: Chosen) => void;
  /** Once rows were deleted or changed: what is drawn is read again. */
  onDone: () => void;
  onOpenEach: (rows: Row[]) => void;
}

export function ChosenBar(props: Props) {
  const { project, name, table, words, chosen, asked } = props;
  const many = count(chosen, props.shown);
  const [setting, setSetting] = useState<{ field: string; value: unknown } | null>(null);
  const [busy, setBusy] = useState(false);
  const fields = settable(table.fields);
  const fieldOf = (field: string) => fields.find((one) => one.name === field);
  if (many === 0) return null;
  const said = `${many.toLocaleString()} ${many === 1 ? words.one : words.many}`;
  /** Does `work` once, the bar held meanwhile; what it refuses is said by `attempt`. */
  const doing = async (work: () => Promise<void>) => {
    if (busy) return;
    setBusy(true);
    try {
      await work();
    } finally {
      setBusy(false);
    }
  };
  const remove = () =>
    doing(async () => {
      const ids = await attempt(() => chosenIds(project, name, asked, chosen));
      if (!ids) return;
      const gone = await attempt(() => rowsApi.batch(project, name, { ids, remove: true }));
      if (!gone) return;
      saidDeleted(gone, said, many > 1);
      props.onChoose(NONE);
      props.onDone();
    });
  const set = () =>
    doing(async () => {
      const field = setting && fieldOf(setting.field);
      if (!setting || !field) return;
      const ids = await attempt(() => chosenIds(project, name, asked, chosen));
      if (!ids) return;
      const done = await attempt(() => rowsApi.batch(project, name, { ids, fields: { [field.name]: setting.value ?? null } }));
      if (!done) return;
      const changed = done.changed?.length ?? 0;
      toast(`${heading(field)} set on ${changed.toLocaleString()} ${changed === 1 ? words.one : words.many}${changed < ids.length ? `; ${(ids.length - changed).toLocaleString()} held it already` : ''}.`);
      setSetting(null);
      props.onDone();
    });
  const copied = () =>
    doing(async () => {
      const rows = await attempt(() => chosenRows(project, name, asked, chosen));
      if (rows) await copy(asText(table.fields, rows), `Copied ${said} as text.`);
    });
  const written = () =>
    doing(async () => {
      const rows = await attempt(() => chosenRows(project, name, asked, chosen));
      if (rows) saveAs(`${project}-${name}-chosen.csv`, toCsv(table.fields, rows));
    });
  const opened = () =>
    doing(async () => {
      const rows = await attempt(() => chosenRows(project, name, asked, chosen));
      if (rows && rows.length > 0) props.onOpenEach(rows);
    });
  const field = setting && fieldOf(setting.field);
  return (
    <div class="chosen-bar" role="toolbar" aria-label="Chosen rows" aria-busy={busy || undefined}>
      <span class="chosen-count" role="status">
        {chosenSaid(many, words.one, words.many)}
      </span>
      {props.writes && fields.length > 0 && (
        <button type="button" aria-expanded={setting !== null} onClick={() => setSetting(setting ? null : { field: fields[0]!.name, value: null })}>
          Set…
        </button>
      )}
      {props.writes && (
        <button type="button" class="danger" disabled={busy} onClick={() => void remove()}>
          Delete
        </button>
      )}
      <button type="button" disabled={busy} onClick={() => void copied()}>
        Copy
      </button>
      <button type="button" disabled={busy} onClick={() => void written()}>
        Export CSV
      </button>
      {props.writes && (
        <button type="button" disabled={busy} onClick={() => void opened()}>
          Open each
        </button>
      )}
      <button type="button" class="ghost icon chosen-let-go" aria-label="Let go of the chosen rows" title="Let go (Escape)" onClick={() => props.onChoose(NONE)}>
        ×
      </button>
      {setting && field && (
        <div class="chosen-set" role="group" aria-label="Set a column of every chosen row">
          <label>
            Column
            <select aria-label="Column" value={setting.field} onChange={(event) => setSetting({ field: event.currentTarget.value, value: null })}>
              {fields.map((one) => (
                <option key={one.name} value={one.name}>
                  {heading(one)}
                </option>
              ))}
            </select>
          </label>
          <FieldInput key={field.name} project={project} field={field} value={setting.value} people={props.people} others={props.named} onChange={(value) => setSetting({ field: field.name, value })} />
          <button type="button" class="primary" disabled={busy} onClick={() => void set()}>
            Set on {said}
          </button>
        </div>
      )}
    </div>
  );
}

/** The way from one chosen row's form to the next and back, at the head of the drawer, as Open each opens them. */
export function RowSteps({ at, of, go }: { at: number; of: number; go: (at: number) => void }) {
  return (
    <span class="row-steps" role="group" aria-label="Chosen rows">
      <button type="button" class="ghost icon" aria-label="Previous chosen row" disabled={at === 0} onClick={() => go(at - 1)}>
        ‹
      </button>
      <span class="faint">
        {at + 1} of {of}
      </span>
      <button type="button" class="ghost icon" aria-label="Next chosen row" disabled={at + 1 >= of} onClick={() => go(at + 1)}>
        ›
      </button>
    </span>
  );
}
