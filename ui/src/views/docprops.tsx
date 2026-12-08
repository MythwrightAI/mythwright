// A document's properties, at the top of Details in its page's tool window
// (`topicdrawer.tsx`, card 840), rows of the list the rest of Details is: the
// fields its library declares beyond its title, its text and where it is, each a
// row of its name and its value
// (`docprops.ts` decides which, and what each offers). One that says nothing says Empty. The block of
// settings at the head of the file is set aside from what is written in
// blocks (`write/blocks.ts`), so this is where it is read and changed in
// Write.
//
// Pressing a value changes it there: a yes or no is a switch, a list (tags)
// is chosen from what the library's documents hold, with a new one typed
// in, a choice from its options, a text or a number written in place, a
// day picked. A relation (`record`, `records`) says what it names by what
// each is called, opens each, and is changed by choosing from that table's
// records by typing (`relation.tsx`). Every change is written through the
// record, so the daemon keeps it where the library keeps the field: beside
// the file, in the file's block, or, for Public, as the file's first line
// (`<!-- public -->`); the page reads the file again where it changed.
// Nothing is changed while the page has changes nobody saved, nor by a
// reader who may not change the document, and each says why on hover.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { closedWhy, isEmpty, keptWhere, offeredFor, propsOf } from '../docprops.ts';
import { attempt, collections, me } from '../store.ts';
import { RENAMING, heading, names, renames } from '../table.ts';
import type { Field, Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { RelationLinks, RelationPick } from './relation.tsx';
import { DayPick } from './daypick.tsx';
import { Editing, Shown } from './table.tsx';
import { useNamed } from './others.ts';
import { useKept } from './returned.tsx';
import { fieldDescription } from '../described.ts';
import { rowsOf } from './within.tsx';

/** The rows, each a name and its value, of the list (`dl`) they are put in. */
export function DocProps({ project, library, record, dirty, only, row: noun = 'document' }: { project: string; library: Collection; record: string; dirty: boolean; only?: (field: Field) => boolean; row?: 'document' | 'row' }) {
  // Kept by the tab, so that a document shown again has its properties from its first frame, and so the room its text
  // has under them, as the text is scrolled back where it was (`returned.tsx`).
  const [row, setRow] = useKept<Row | null>(`props:${record}`, null);
  const read = () => void api.record(record).then(setRow, () => setRow(null));
  useEffect(read, [record]);
  useEvents(RENAMING, (event) => renames(event, project, [library.name]) && read(), [project, library.name, record]);
  // The library's documents, for the tags they hold already.
  const all = rowsOf(project, library.name);
  // A row of a table (card 1048) shows what `only` lets through of its fields; a document what its library declares beyond its file.
  const fields = only ? library.fields.filter((field) => !field.hidden && only(field)) : propsOf(library.fields);
  if (!row || fields.length === 0) return null;
  const closed = closedWhy(me.value?.principal.scopes ?? [], library, dirty, noun);
  const change = async (field: Field, next: unknown) => {
    if (JSON.stringify(next ?? null) === JSON.stringify(row.data[field.name] ?? null)) return;
    const done = await attempt(() => api.setRecord(row.id, { [field.name]: next }));
    if (done) {
      setRow(done);
      all.read();
    }
  };
  return fields.map((field) => (
    <div key={field.name} class="doc-prop" data-prop={field.name}>
      <dt class="faint" title={noun === 'row' ? (fieldDescription(field) ?? heading(field)) : `${heading(field)}. ${keptWhere(field, library)}`}>{heading(field)}</dt>
      <dd>
        {names(field) ? (
          <Relation project={project} field={field} row={row} closed={closed} onChanged={setRow} />
        ) : (
          <Value field={field} value={row.data[field.name]} offered={offeredFor(field, all.rows.value ?? [])} closed={closed} onChange={(next) => void change(field, next)} />
        )}
      </dd>
    </div>
  ));
}

/** One property's value, and what it is changed with, there: a switch for a yes or no, and the cell's editor for anything else. */
function Value({ field, value, offered, closed, onChange }: { field: Field; value: unknown; offered: string[]; closed: string | null; onChange: (next: unknown) => void }) {
  const [editing, setEditing] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  // Pressed anywhere else, it is left, and what was chosen is written, as when the caret leaves it.
  useEffect(() => {
    if (!editing) return;
    const away = (event: PointerEvent) => {
      if (box.current?.contains(event.target as Node)) return;
      const active = document.activeElement;
      if (active instanceof HTMLElement && box.current?.contains(active)) active.blur();
    };
    window.addEventListener('pointerdown', away, true);
    return () => window.removeEventListener('pointerdown', away, true);
  }, [editing]);
  const name = heading(field);
  if (field.kind === 'flag') {
    const on = value === true;
    return (
      <label class={closed ? 'doc-prop-flag closed' : 'doc-prop-flag'} title={closed ?? (on ? `Turn ${name} off` : `Turn ${name} on`)}>
        <input type="checkbox" role="switch" class="switch" aria-label={name} checked={on} disabled={closed !== null} onChange={(event) => onChange(event.currentTarget.checked)} />
      </label>
    );
  }
  // A day reads as any other value, a calendar's mark before it, and is chosen from the client's calendar (card 849).
  if (field.kind === 'date') {
    return <DayPick class="doc-prop-value doc-prop-day" value={typeof value === 'string' ? value : null} label={name} closed={closed} onChange={(next) => onChange(next)} />;
  }
  if (editing && !closed) {
    return (
      <div class="doc-prop-pick" ref={box}>
        <Editing
          field={{ ...field, of: offered }}
          value={value}
          people={[]}
          onDone={(next) => {
            setEditing(false);
            if (next !== undefined) onChange(next);
          }}
        />
      </div>
    );
  }
  return (
    <button type="button" class={closed ? 'ghost doc-prop-value closed' : 'ghost doc-prop-value'} aria-label={`${name}: ${isEmpty(value) ? 'Empty' : 'change it'}`} title={closed ?? `Change ${name}`} aria-disabled={closed !== null} onClick={() => !closed && setEditing(true)}>
      {isEmpty(value) ? <span class="doc-prop-empty">Empty</span> : <Shown field={field} value={value} people={[]} />}
    </button>
  );
}

/** One relation of the document: what it names, each opened from here, and the picker that changes it. */
function Relation({ project, field, row, closed, onChanged }: { project: string; field: Parameters<typeof RelationPick>[0]['field']; row: Row; closed: string | null; onChanged: (row: Row) => void }) {
  const of = field.of[0] ?? '';
  // What it names is read by id as it is named, never the table it names whole (`others.ts`).
  const others = useNamed(project, [field], '');
  const table = (collections.value[project] ?? []).find((one) => one.name === of);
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
          project={project}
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
  const why = closed ?? `Choose what of ${of} this names`;
  return (
    <span class="doc-prop-relation">
      {isEmpty(value) ? <span class="doc-prop-empty">Empty</span> : <RelationLinks project={project} field={field} value={value} others={others} />}
      <button type="button" class="ghost doc-prop-change" disabled={closed !== null || !table} title={why} aria-label={`Change ${heading(field)}`}
        onClick={() => {
          chosen.current = value;
          picked.current = true;
          setPicking(true);
        }}
      >
        {isEmpty(value) ? 'Choose' : 'Change'}
      </button>
    </span>
  );
}
