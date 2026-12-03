// What names a row, shown on it (card 851), as plain values with cases
// (`namedhere.test.ts`); `views/namedhere.tsx` draws them.
//
// Two ways, as the owner chose both. (A) A relation turned on for its column
// (`shown_on`, from its head's menu: Show on Weeks) shows on each row it
// names, among that row's properties, the rows that name it: a week its days,
// each a chip that opens it. (B) A page's Linked entries block, put in with
// the `/` menu: a small live table of the rows of a table that name the page,
// written as a block of code that stays text an agent can write:
//
//   ```linked
//   table: days          the table whose rows are listed
//   by: week             its column that names the page
//   show: day, mood      the columns shown after each row's name, in order
//   ```
//
// Nothing is kept for either: what is shown is read from the rows as they are
// (`GET /api/records/{id}/named`), again as they change.

import type { Field } from './table.ts';
import { heading } from './table.ts';

/** The language of a Linked entries block. */
export const LINKED = 'linked';

/** What a Linked entries block says: the table, its column that names the page, and the columns it shows. */
export interface Linked {
  table: string;
  by: string;
  show: string[];
}

/** A Linked entries block's text read, or what is wrong with it, in one line. */
export function linkedOf(text: string): Linked | { wrong: string } {
  const said: Record<string, string> = {};
  for (const line of text.split('\n')) {
    if (line.trim() === '') continue;
    const at = line.indexOf(':');
    if (at < 0) return { wrong: `“${line.trim()}” is not a line of a Linked entries block: each says \`table:\`, \`by:\` or \`show:\`` };
    said[line.slice(0, at).trim().toLowerCase()] = line.slice(at + 1).trim();
  }
  const unknown = Object.keys(said).find((key) => !['table', 'by', 'show'].includes(key));
  if (unknown) return { wrong: `\`${unknown}\` is not said of a Linked entries block: it says \`table:\`, \`by:\` and \`show:\`` };
  if (!said.table) return { wrong: 'A Linked entries block says which table it lists: `table: days`' };
  if (!said.by) return { wrong: `A Linked entries block says which column of ${said.table} names the page: \`by: week\`` };
  const show = (said.show ?? '').split(',').map((one) => one.trim()).filter(Boolean);
  return { table: said.table, by: said.by, show };
}

/** A Linked entries block's text, as `linkedOf` reads it back. */
export function linkedText(linked: Linked): string {
  return [`table: ${linked.table}`, `by: ${linked.by}`, ...(linked.show.length ? [`show: ${linked.show.join(', ')}`] : [])].join('\n');
}

/** The columns a Linked entries block shows of a table with these fields: those it says that are there, else none. */
export function shownOf(linked: Linked, fields: Field[]): Field[] {
  return linked.show.flatMap((name) => fields.find((one) => one.name === name) ?? []);
}

/** A column turned on or off among those a block shows, the others kept in their order. */
export function toggled(linked: Linked, field: string): Linked {
  const show = linked.show.includes(field) ? linked.show.filter((one) => one !== field) : [...linked.show, field];
  return { ...linked, show };
}

/** A relation shown on a row: the table whose rows name it, and by which column. */
export interface Shown {
  table: string;
  field: string;
}

/**
 * What a relation shown on a row is called there: what the table naming it is called (a week's Days), and, where two
 * columns of one table are shown, the column after it (Days · Also), as Notion calls a relation's other side.
 */
export function shownCalled(one: Shown, all: Shown[], called: (table: string) => string, fieldOf: (table: string, field: string) => Field | undefined): string {
  const table = called(one.table);
  const twice = all.filter((other) => other.table === one.table).length > 1;
  if (!twice) return table;
  const field = fieldOf(one.table, one.field);
  return `${table} · ${field ? heading(field) : one.field}`;
}

/** What the `/` menu offers of Linked entries for a page whose row is of `table`: one line for each column of the project's tables that names its rows. */
export function linkedOffers(naming: Shown[], called: (table: string) => string, fieldOf: (table: string, field: string) => Field | undefined): { title: string; says: string; also: string; text: string }[] {
  return naming.map((one) => {
    const field = fieldOf(one.table, one.field);
    const by = field ? heading(field) : one.field;
    return {
      title: `Linked entries: ${called(one.table)} by ${by}`,
      says: `The rows of ${called(one.table)} whose ${by} is this page, as they change`,
      also: 'linked entries rows table relation database backlinks named',
      text: '```' + LINKED + '\n' + linkedText({ table: one.table, by: one.field, show: [] }) + '\n```',
    };
  });
}
