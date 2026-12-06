// A table on a page (card 905, B2), as plain text: the block that names a table by its part's row, how it is laid
// out, and whether the page is the table. The daemon reads it the same, case for case (`kernel::topics::tabled`,
// `tabledcases.json`).
//
//   ```table
//   page: @-topics-120     the table's part row: its row holds no name, so the text names no table
//   layout: board          a kind of view; or `view: <name>`, a saved view of the table
//   full: true             the page is the table, where nothing else but sub-page blocks is in its body
//   ```
//
// A form on a page (card 926, F8) is a block laid out as one, naming the form by its id and no page's row:
// `layout: form`, `form: form_<id>` and, where it is another's than the page's, `project: <id>`. It is drawn
// through the form, never the table.
//
// A bare `layout:` is drawn with what it goes by taken as a new view takes it (`goesBy`, `table.ts`): a board by the
// first choice, a calendar by the first date, else `created`; an order by the first `list` or `records` field of its
// own table; a chart and a graph, which need what no word says, as a table with a note.

import { held, without } from './pageblocks.ts';

/** The kinds of view a block may name, as a table's views have them. */
export const TABLED_LAYOUTS = ['table', 'board', 'list', 'gallery', 'calendar', 'order', 'study', 'chart', 'graph', 'form'] as const;

/** A table block as written. */
export interface Tabled {
  /** The table's part row; nothing for a form, which is named by its id. */
  page: string | null;
  layout: string | null;
  view: string | null;
  full: boolean;
  /** Laid out as a form: the form's id (card 926, F8), and its project where it is not the page's. */
  form: string | null;
  project: string | null;
}

/** Said where a block laid out as a form names none. */
const NO_FORM = "`layout: form` names its form: `form: form_<id>`, as the editor's insert writes it";

/** Whether a word is written as a row's id is. */
const isRow = (word: string) => /^[A-Za-z0-9@\-_:.]+$/.test(word);

/** The keys a block may say, as its sentences say them. */
const KEYS = '`page:`, `layout:` or `view:`, and `full:`; or `layout: form`, `form:` and `project:`';

/** Said where a layout needs what no word gives and is drawn as a table. */
export const AS_TABLE = 'drawn as a table: name a saved view';

/** The block read from the lines inside its fence, or what is wrong with it. */
export function tabledOf(inside: string): Tabled | { wrong: string } {
  let page: string | null = null;
  let layout: string | null = null;
  let view: string | null = null;
  let full = false;
  let form: string | null = null;
  let project: string | null = null;
  for (const line of inside.split('\n').map((one) => one.trim()).filter(Boolean)) {
    const pair = /^([^:]*):(.*)$/.exec(line);
    if (!pair) return { wrong: `\`${line}\` is not a line of a table block: write ${KEYS}` };
    const key = pair[1]!.trim();
    const value = pair[2]!.trim();
    if (key === 'page') page = value;
    else if (key === 'layout') layout = value;
    else if (key === 'view') view = value;
    else if (key === 'form') form = value;
    else if (key === 'project') project = value;
    else if (key === 'full') {
      if (value === 'true' || value === 'yes') full = true;
      else if (value === 'false' || value === 'no') full = false;
      else return { wrong: `\`full: ${value}\` says neither: write \`full: true\` or \`full: false\`` };
    } else return { wrong: `a table block has no \`${key}\`: it says ${KEYS}` };
  }
  if (layout !== null && view !== null) return { wrong: 'a table block says `layout:` or `view:`, not both' };
  if (view !== null && !view) return { wrong: '`view:` names a saved view of the table' };
  if (layout !== null && !(TABLED_LAYOUTS as readonly string[]).includes(layout)) return { wrong: `\`layout: ${layout}\` is no kind of view: it is one of ${TABLED_LAYOUTS.join(', ')}` };
  const laid = view === null ? (layout ?? 'table') : null;
  if (laid !== 'form') {
    if (form !== null || project !== null) return { wrong: '`form:` and `project:` are said with `layout: form` and nothing else' };
    if (!page || !isRow(page)) return { wrong: "a table block names its table's row: `page: @-topics-<n>`, as the editor's insert writes it" };
    return { page, layout: laid, view, full, form: null, project: null };
  }
  if (page !== null) return { wrong: "a form is named by its id and not by a page's row: leave `page:` out, and say `form:`" };
  if (form === null || !isRow(form)) return { wrong: NO_FORM };
  if (project !== null && !isRow(project)) return { wrong: '`project:` names the form\'s project by its id, as `project: shop`' };
  return { page: null, layout: laid, view, full, form, project };
}

/** The table block a page is, where its body is one saying `full: true` and nothing else but sub-page blocks. */
export function fullOf(body: string, sub: (page: string) => boolean): Tabled | null {
  let rest = body;
  for (const one of held(body, sub).reverse()) rest = without(rest, one.page, sub);
  const lines = rest.trim().split('\n');
  const open = /^(`{3,})table\s*$/.exec(lines[0]?.trim() ?? '');
  const close = lines[lines.length - 1]?.trim() ?? '';
  if (!open || lines.length < 2 || !close.startsWith(open[1]!) || close.replace(/`/g, '') !== '') return null;
  const read = tabledOf(lines.slice(1, -1).join('\n'));
  return 'wrong' in read || !read.full ? null : read;
}

/** A field of the table, as far as a bare layout needs it. */
export interface TabledField {
  name: string;
  kind: string;
  /** For a `records` field, whether it is of the table's own records. */
  own: boolean;
}

/** How a bare `layout` is drawn for a table with these fields: the kind, what it goes by, and a note where it is drawn as another. */
export function bareOf(layout: string, fields: TabledField[]): { kind: string; by: string | null; note: string | null } {
  const first = (kinds: string[], own: boolean) => fields.find((field) => kinds.includes(field.kind) && (!own || field.kind !== 'records' || field.own))?.name ?? null;
  const asTable = { kind: 'table', by: null, note: AS_TABLE };
  if (layout === 'board') {
    const by = first(['choice'], false);
    return by ? { kind: 'board', by, note: null } : asTable;
  }
  if (layout === 'calendar') return { kind: 'calendar', by: first(['date'], false) ?? 'created', note: null };
  if (layout === 'order') {
    const by = first(['list', 'records'], true);
    return by ? { kind: 'order', by, note: null } : asTable;
  }
  if (layout === 'chart' || layout === 'graph' || !(TABLED_LAYOUTS as readonly string[]).includes(layout)) return asTable;
  return { kind: layout, by: null, note: null };
}

/** The block the editor's insert writes for the table whose row is `page`. */
export function tabledBlock(page: string, layout = 'table'): string {
  return `\`\`\`table\npage: ${page}\nlayout: ${layout}\n\`\`\``;
}

/** The block the editor's insert writes for the form `form`, naming its project where it is not the page's. */
export function formBlock(form: string, project?: string): string {
  return `\`\`\`table\nlayout: form\nform: ${form}\n${project ? `project: ${project}\n` : ''}\`\`\``;
}
