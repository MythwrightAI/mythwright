// A field that names records of another table (`record`, `records`), as a
// relation is in Notion: what it names is shown by what each is called,
// each opens what it names, and what it names is chosen from that table's
// records by typing some of what one is called, never by writing an id.
//
// The picker is the client's one way of choosing (`select.tsx`): what is
// chosen sits as tags, typing narrows what is offered, and two records
// called the same are told apart by their ids (`choosable`). It is used in
// a table's cell, in a record's form and among a document's properties
// (`docprops.tsx`), so a relation is chosen the same way wherever it is.
// In a record's form what it names is shown once, as the picker's tags:
// a tag's name is pressed for a menu that goes to what it names (Go to
// card), as a relation's value is opened in Notion.

import { api } from '../api.ts';
import { fileOf } from '../library.ts';
import { Select } from '../select.tsx';
import { rowWords } from '../sits.ts';
import { collections, openTab, showCard } from '../store.ts';
import { choosable, idsOf, namedAll } from '../table.ts';
import type { Field, Named } from '../table.ts';
import { showRow } from './records.tsx';
import { offer } from './rowmenu.tsx';

/**
 * Opens the record `id` of the table `name`: a document as its file, a
 * card on its board, any other record in its table's form. Its row is taken from what was read
 * of the table where it was (`rows`), and asked for where it was not.
 */
export function openNamed(project: string, name: string, id: string, rows?: Named[string]['rows']): void {
  // A card opens on its board, where cards are opened.
  if (name === 'board') {
    showCard(id, project);
    return;
  }
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  if (table?.store !== 'documents') {
    showRow(project, name, id);
    return;
  }
  const row = rows?.find((one) => one.id === id);
  if (row) openTab({ kind: 'file', project, path: fileOf(table, row) });
  else void api.record(id).then((read) => openTab({ kind: 'file', project, path: fileOf(table, read) }), () => showRow(project, name, id));
}

/** What one record of the table `name` is gone to as: a card on a board, and else what the table calls one of its rows. */
export function goneToAs(project: string, name: string): string {
  if (name === 'board') return 'card';
  return rowWords((collections.value[project] ?? []).find((one) => one.name === name) ?? name).one;
}

/**
 * What a relation names, each by what it is called and pressed to open
 * it; one that is gone is said as it was named, struck, and opens nothing.
 */
export function RelationLinks({ project, field, value, others }: { project: string; field: Field; value: unknown; others: Named }) {
  const of = field.of[0] ?? '';
  const all = namedAll(field, value, others);
  if (all.length === 0) return null;
  return (
    <span class="relation-links">
      {all.map((one) =>
        one.gone ? (
          <span key={one.id} class="cell-names gone" title={`There is no ${one.id} in ${of} any more`}>
            <s>{one.words}</s>
          </span>
        ) : (
          <button key={one.id} type="button" class="relation-link" title={`Open ${one.words}, of ${of}`} aria-label={`Open ${one.words}`} onClick={() => openNamed(project, of, one.id, others[of]?.rows)}>
            {one.words}
          </button>
        ),
      )}
    </span>
  );
}

/**
 * What a relation names, chosen from the records of the table it names:
 * typing narrows them, and one is chosen (`record`) or as many as are
 * wanted (`records`). It says each change as ids, or nothing for none.
 * Given the project (a record's form), each one chosen that is there is
 * pressed for a menu that goes to it.
 */
export function RelationPick({ project, field, value, others, self, label, focused, placeholder, onChange }: { project?: string; field: Field; value: unknown; others: Named; self?: string; label: string; focused?: boolean; placeholder?: string; onChange: (next: string | string[] | null) => void }) {
  const many = field.kind === 'records';
  const from = choosable(field, value, others, self);
  const held = idsOf(value);
  const of = field.of[0] ?? '';
  const gone = new Set(namedAll(field, value, others).filter((one) => one.gone).map((one) => one.id));
  const opens = (item: unknown) => {
    const one = from.find((each) => each.name === String(item));
    if (!project || !one || gone.has(one.id)) return null;
    return (button: HTMLElement) => {
      const at = button.getBoundingClientRect();
      const go = { label: `Go to ${goneToAs(project, of)}`, act: () => openNamed(project, of, one.id, others[of]?.rows) };
      offer({ x: at.left, y: at.bottom + 4 }, [go], { from: button, label: one.name });
    };
  };
  return (
    <Select
      label={label}
      chosen={from.filter((one) => held.includes(one.id)).map((one) => one.name)}
      options={from.map((one) => one.name)}
      many={many}
      clears={!many}
      focused={focused}
      placeholder={placeholder}
      opens={opens}
      onChange={(next) => {
        const ids = from.filter((one) => next.map(String).includes(one.name)).map((one) => one.id);
        onChange(many ? ids : (ids[0] ?? null));
      }}
    />
  );
}
