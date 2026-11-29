// A document's properties, at the top of its page as Notion has them: the
// fields its library declares beyond its title, its text and where it is,
// each with what the document's settings block says of it. The block is
// set aside from what is written in blocks (`write/blocks.ts`), so this is
// where it is read and changed in Write.
//
// A relation (`record`, `records`) says what it names by what each is
// called, opens each, and is changed by choosing from that table's records
// by typing (`relation.tsx`); the change is written through the record, so
// the daemon writes it into the file's block and the page reads the file
// again. Nothing is changed while the page has changes nobody saved: the
// file would be written under them. Other fields are said as their cells
// say them, and are changed in the library's table.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { attempt, collections } from '../store.ts';
import { RENAMING, heading, names, renames } from '../table.ts';
import type { Named, Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { RelationLinks, RelationPick } from './relation.tsx';
import { Shown } from './table.tsx';
import { rowsOf } from './within.tsx';

/** The fields that are the file itself, and so no property of it. */
const OF_THE_FILE = ['title', 'body', 'path'];

export function DocProps({ project, library, record, dirty }: { project: string; library: Collection; record: string; dirty: boolean }) {
  const [row, setRow] = useState<Row | null>(null);
  const read = () => void api.record(record).then(setRow, () => setRow(null));
  useEffect(read, [record]);
  useEvents(RENAMING, (event) => renames(event, project, [library.name]) && read(), [project, library.name, record]);
  const fields = library.fields.filter((field) => !OF_THE_FILE.includes(field.name) && !field.hidden);
  if (!row || fields.length === 0) return null;
  return (
    <div class="page doc-props-band">
    <dl class="doc-props" aria-label="Properties">
      {fields.map((field) => (
        <div key={field.name} class="doc-prop">
          <dt class="faint">{heading(field)}</dt>
          <dd>{names(field) ? <Relation project={project} field={field} row={row} dirty={dirty} onChanged={setRow} /> : <Shown field={field} value={row.data[field.name]} people={[]} />}</dd>
        </div>
      ))}
    </dl>
    </div>
  );
}

/** One relation of the document: what it names, each opened from here, and the picker that changes it. */
function Relation({ project, field, row, dirty, onChanged }: { project: string; field: Parameters<typeof RelationPick>[0]['field']; row: Row; dirty: boolean; onChanged: (row: Row) => void }) {
  const of = field.of[0] ?? '';
  const held = rowsOf(project, of);
  useEffect(() => held.read(), [held]);
  const table = (collections.value[project] ?? []).find((one) => one.name === of);
  const others: Named = table ? { [of]: { fields: table.fields, rows: held.rows.value ?? [] } } : {};
  const [picking, setPicking] = useState(false);
  const value = row.data[field.name];
  // What was last chosen while the picker is open, written as it is left.
  const chosen = useRef<unknown>(value);
  const picked = useRef(false);
  const change = async (next: unknown) => {
    // Chosen and then left, it is written once.
    if (!picked.current) return;
    picked.current = false;
    setPicking(false);
    if (JSON.stringify(next ?? null) === JSON.stringify(value ?? null)) return;
    const done = await attempt(() => api.setRecord(row.id, { [field.name]: next }));
    if (done) onChanged(done);
  };
  if (picking) {
    return (
      <div
        class="doc-prop-pick"
        onFocusOut={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget as Node | null)) void change(chosen.current);
        }}
        onKeyDown={(event) => {
          if (event.key !== 'Escape') return;
          picked.current = false;
          setPicking(false);
        }}
      >
        <RelationPick
          field={field}
          value={value}
          others={others}
          self={row.id}
          label={heading(field)}
          focused
          onChange={(next) => {
            chosen.current = next;
            // One record is one press, written at once; several are written as the picker is left.
            if (field.kind === 'record') void change(next);
          }}
        />
      </div>
    );
  }
  const why = dirty ? 'Save the document first: this is written into its file, under what is not saved yet.' : `Choose what of ${of} this names`;
  return (
    <span class="doc-prop-relation">
      <RelationLinks project={project} field={field} value={value} others={others} />
      <button type="button" class="ghost doc-prop-change" disabled={dirty || !table} title={why} aria-label={`Change ${heading(field)}`}
        onClick={() => {
          chosen.current = value;
          picked.current = true;
          setPicking(true);
        }}
      >
        {value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0) ? 'Choose' : 'Change'}
      </button>
    </span>
  );
}
