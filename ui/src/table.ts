// A table: records with fields, and the ways it is laid out.
//
// What a project keeps (its board's cards, and whatever else a blueprint
// declares) is a table underneath: a row a record, a column a field. A
// board, a list and a gallery are the same rows laid out another way, and
// which is looked at is the reader's choice, not a different thing. This
// is the part of that with no page in it: which columns there are and in
// what order, which layouts a table can be given, and the order of rows.

import { isMoment } from './days.ts';
import { fromOnly, sortsOf } from './viewfilter.ts';
import { retained } from './filtergroups.ts';
import type { FilterPart } from './viewfilter.ts';
import type { Colouring } from './tinting.ts';
import type { Button } from './buttons.ts';
import type { FormSaid } from './formsapi.ts';

/** A field as its collection declares it. */
export interface Field {
  name: string;
  /** `text`, `choice`, `actor`, `list`, `number`, `flag`, `date`, `record`, `records`, `document` or `button`, which holds nothing. */
  kind: string;
  /** For a choice: what can be chosen, in order. For a record, or records: the one collection whose records it names. */
  of: string[];
  required: boolean;
  /** Its table says it is left out of a view until somebody shows it there. It is no more private for that. */
  hidden?: boolean;
  /** Its table says a change of it alone is no news of the record: what is kept on a record beside what happened to it. */
  quiet?: boolean;
  /** The words its table offers whoever fills it, for a text that takes any word. */
  suggests?: string[];
  /** Its table says its words are a time of day with the zone it is in after it: a time written with none is given the reader's own (`zoned.ts`). */
  zoned?: boolean;
  /** The icon its column is drawn with, by name: what its table declared, and what somebody chose, which stands over that (`icons.ts`). */
  icon?: string | null;
  icon_chosen?: string | null;
  /** Its table says it is a list of scopes that a record gives somebody (`takes: each`), and what such a list stands for where a record leaves it unsaid (`scopes.ts`). */
  takes_each?: boolean;
  /** Of such a list, what it stands for; of a choice, the one word nothing chosen stands for (a card's priority, `normal`: `nothingSaid`). */
  unsaid?: string[];
  /** What giving it a value takes beside what changing the record does, and what giving it one of its values takes, as its table says (`added.ts` says both to whoever asks): one scope as a word, several, every one of which is asked, as a list. */
  takes?: string | string[] | null;
  takes_of?: Record<string, string | string[]>;
  /** Somebody who looks at the table added it: it is the table's and no blueprint's (`added.ts`). */
  added?: boolean;
  /** What somebody called its column, which stands over its name where the column is headed and nowhere else. */
  label_chosen?: string | null;
  /** Of a relation: the rows it names show the rows that name them, as a property of theirs (card 851, `namedhere.ts`). */
  shown_on?: boolean;
  /** Of a relation shown so: the chart the rows that name a row are drawn as there, rather than listed (card 886, `shownchart.ts`). */
  shown_chart?: ChartSaid | null;
  /** Of a choice, the colour each option is drawn in, by the option: as its table declared, and as somebody chose, which stands over that (`hues.ts`). */
  colours?: Record<string, string>;
  colours_chosen?: Record<string, string>;
  /** What it is for, as its table declared and as somebody chose, which stands over that; and of a choice what each option means and a longer name of it, by the option, the same two ways (`described.ts`). */
  description?: string | null;
  description_chosen?: string | null;
  descriptions?: Record<string, string>;
  descriptions_chosen?: Record<string, string>;
  labels?: Record<string, string>;
  labels_chosen?: Record<string, string>;
  /** What its column is headed by, as its table declared (card 1092): what somebody called it stands over it. */
  label?: string | null;
  /** Where it is shown in a row's form, as its table declared: only where each field named holds one of the words (`shownif.ts`). */
  shown_if?: Record<string, string[]>;
  /** What whoever fills it is offered beside the words it suggests, as its table declared: `blueprints`, the project's (`offered.ts`). */
  offers?: string | null;
  /** Where it is among the fields a record is called by, from 1, as its table says (`knownBy`). */
  calls?: number | null;
  /** It is one of what every row has and nobody writes, read from the row and not what it holds (`stamps.ts`). */
  stamp?: boolean;
  /** Its words say where a file is, as its table declared and as somebody chose, which stands over that (`machinefile.ts`). */
  file?: boolean;
  file_chosen?: boolean | null;
  /** The field of the same table that names each row back, kept in step by the daemon (`blocked.ts`). */
  reverse?: string;
  /** It names the rows this one waits on: the table's dependencies, with `reverse` what each blocks. */
  depends?: boolean;
  /** Of a board's dependency, what moving a blocked card to Doing does: `warn` or `refuse`; nothing for `allow`. */
  blocked_start?: string;
  /** Of a board's dependency, what becomes of a card freed, and who chose it (`crossboard.ts`). */
  freed?: { to: string; by: string };
  /** Of a button, what a press of it does (`buttons.ts`); a button with nothing said opens its row in the drawer. */
  button?: Button | Button[] | null;
}

/** What a table says of how it is shown, as its blueprint declared it (`sits.ts`). */
export interface Sits {
  /** The table of the same project it sits beside. */
  beside?: string | null;
  /** The field of its own that says what of that table a row is about. */
  about?: string | null;
  /** Its columns in groups: headings in the order they are drawn, each with the fields under it in order (`groups.ts`). */
  groups?: Group[] | null;
  /** `false` where its rows are written only by the commands and blueprints that keep it (`byhand.ts`). */
  by_hand?: boolean | null;
  /** `false` where somebody who may change its columns said so of it (`byhand.ts`). */
  by_hand_chosen?: boolean | null;
  /** What it is called for people, as its blueprint declared it, and what somebody called it, which stands over that (`called.ts`). */
  title?: string | null;
  title_chosen?: string | null;
  /** What it is for, in a sentence, said under its head. */
  description?: string | null;
  /** The model it is, where it is one (`typed::models`): what the daemon itself reads of its rows. */
  model?: string | null;
  /** Its columns by name in the order somebody put them in, which its `fields` are handed out in (card 1138); nothing, where nobody did. */
  order_chosen?: string[] | null;
}

/** What the daemon says of a table beside what it holds: when the table itself was last written, and what reading or changing it takes beyond the usual. */
export interface Guarded {
  updated?: number;
  reads?: string | null;
  takes?: string | null;
  /** The table of the same project whose rows its own steer: a row here is written by whoever could write each of those. */
  steers?: string | null;
}

/** A heading, and the fields drawn under it. */
export interface Group {
  name: string;
  fields: string[];
}

/** The words a field offers whoever fills it: those its table says, for a text; none for anything else. */
export function offeredBy(field: Field): string[] {
  return field.kind === 'text' ? (field.suggests ?? []) : [];
}

/**
 * What a list field offers to be chosen: what its table declared, in its order, then every other word the
 * rows already hold in it, alphabetically. A card's labels are picked from those already on its board's
 * cards, not typed again for each.
 */
export function inUse(fields: Field[], name: string, rows: Row[]): string[] {
  const declared = fields.find((field) => field.name === name)?.of ?? [];
  const known = new Set(declared);
  const held = new Set<string>();
  for (const row of rows) {
    const value = row.data[name];
    for (const one of Array.isArray(value) ? value : []) {
      const word = String(one).trim();
      if (word !== '' && !known.has(word)) held.add(word);
    }
  }
  return [...declared, ...[...held].sort((a, b) => a.localeCompare(b, undefined, { sensitivity: 'base' }) || (a < b ? -1 : a > b ? 1 : 0))];
}

/** A record, whatever it is a record of. */
export interface Row {
  id: string;
  number: number;
  data: Record<string, unknown>;
  position: number;
  created: number;
  updated: number;
  /** Who made it, and when it was last edited and by whom, where the daemon said (`stamps.ts`). */
  created_by?: string | null;
  edited?: number | null;
  edited_by?: string | null;
  /** How many cards of other boards each field names that whoever reads may not read: kept from them (card 1119). */
  withheld?: Record<string, number>;
  /** Its page says something (card 1114): a window says only that, its words read with the row alone. */
  paged?: boolean;
}

export interface Layout {
  kind: 'table' | 'board' | 'list' | 'gallery' | 'calendar' | 'order' | 'study' | 'chart' | 'graph' | 'form';
  name: string;
  says: string;
}

/**
 * Where a table is kept, said in a few words at the head of its page, with
 * a sentence for whoever points at them. Nothing is said of one kept in
 * the installation's own database: that is where anything is, unless its
 * blueprint chose otherwise.
 */
export function keptIn(table: { name: string; store: string; at?: string | null }, what = 'record'): { words: string; more: string } | null {
  if (table.store === 'files') {
    return { words: `kept as files in ${table.name}/`, more: `Each ${what} is a file in the project's ${table.name} folder` };
  }
  if (table.store === 'service') {
    const at = table.at ?? '';
    return {
      words: `kept in a database at ${at.replace(/^https?:\/\//, '') || 'an address that is not known'}`,
      more: `The ${what}s are kept by a store service: a database that a blueprint made and hosts${at ? `, at ${at}` : ''}`,
    };
  }
  return null;
}

/** Every way a table can be laid out, in the order they are offered. */
export const LAYOUTS: Layout[] = [
  { kind: 'table', name: 'Table', says: 'A row a record, a column a field.' },
  { kind: 'board', name: 'Board', says: 'In columns, by one of their choices.' },
  { kind: 'list', name: 'List', says: 'A line a record.' },
  { kind: 'gallery', name: 'Gallery', says: 'A card a record.' },
  { kind: 'calendar', name: 'Calendar', says: 'On the days one of their dates says.' },
  { kind: 'chart', name: 'Chart', says: 'Drawn as bars, lines or points: over time where a date is along it.' },
  { kind: 'graph', name: 'Graph', says: 'A thing a row, and a line for each row or thing it names.' },
  { kind: 'study', name: 'Study', says: 'The ones due, one at a time, as flashcards: asked, answered and graded.' },
  { kind: 'order', name: 'Order', says: 'What can be begun now, and what waits on what.' },
  { kind: 'form', name: 'Form', says: 'Questions others answer to add a row.' },
];

/**
 * The field a record is known by: a text its table says calls a row first
 * (`calls: 1`, as a table made from a file says of its first column), else
 * the one called `title`, else its first text.
 */
export function titleField(fields: Field[]): Field | undefined {
  // A text field a row is called by alone (a table made from a file, card 818) is its title; a row called by several
  // fields together (an attempt by its card and contender) keeps the title it had.
  const alone = fields.filter((field) => field.calls).length === 1;
  return (alone ? fields.find((field) => field.calls === 1 && field.kind === 'text') : undefined) ?? fields.find((field) => field.name === 'title') ?? fields.find((field) => field.kind === 'text');
}

// What is glanced at comes before what is read: a choice, who, what it
// names, the labels, a day, a number, a tick, and long text last.
const ORDER = ['choice', 'actor', 'record', 'records', 'list', 'date', 'number', 'flag', 'text'];

/**
 * The columns of a table: what a record is known by first, then the rest
 * by kind. Where somebody put the table's columns in an order (`chosen`,
 * its `order_chosen`, card 1138), the daemon hands them out in it, and
 * they stand so, what a record is known by still first.
 */
export function columns(fields: Field[], chosen?: readonly string[] | null): Field[] {
  const title = titleField(fields);
  if (chosen?.length) return title ? [title, ...fields.filter((field) => field !== title)] : fields;
  const rank = (field: Field) => (ORDER.indexOf(field.kind) + ORDER.length + 1) % (ORDER.length + 1);
  const rest = fields.filter((field) => field !== title).sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name));
  return title ? [title, ...rest] : rest;
}

/**
 * The layouts a table with these fields can be given, always in the one
 * order they are offered in: where one stands is nothing to do with which
 * a view is laid out as now, so the one chosen is found where it was. (The
 * ways a table's views were laid out came first once, and choosing another
 * for a view moved it to the front under the pointer.) A board needs a
 * choice to make columns of, and an order a field in which a record says
 * which others come before it: one that names records of some table, or
 * the one a view of the table already goes by. A graph needs a field that
 * names records, or a view laid out as one already. The rest can be drawn
 * of anything.
 */
export function layouts(fields: Field[], views: { kind: string }[] = [], order: boolean = orderOffered(), formable = false): Layout[] {
  const ordered = order && (views.some((view) => view.kind === 'order') || fields.some((field) => field.kind === 'records'));
  // A graph draws rows and what they name: offered where a row can name something, or where a view is one already.
  const linked = fields.some((field) => field.kind === 'record' || field.kind === 'records') || views.some((view) => view.kind === 'graph');
  // A form is offered on a table of this factory that the reader may change, or where a view is one already (card 926, F6).
  const forms = formable || views.some((view) => view.kind === 'form');
  return LAYOUTS.filter((layout) => (layout.kind !== 'board' || fields.some((field) => field.kind === 'choice')) && (layout.kind !== 'order' || ordered) && (layout.kind !== 'graph' || linked) && (layout.kind !== 'form' || forms));
}

/**
 * Whether a table's records by what comes first are offered: the order's
 * tab, and Order among the ways a view is laid out. They are not, for now.
 * On a board whose cards name nothing they wait on, which is every board
 * until its work is broken down into cards that do, the order is every
 * card side by side, and says less than the board beside it. The view is
 * still declared, kept and drawn as it was, so that it comes back by this
 * one answer once cards are grouped and broken down; a browser told so
 * (`client.order` is `on`) is offered it meanwhile, which is how the check
 * of it goes on holding it.
 */
export function orderOffered(): boolean {
  try {
    return typeof localStorage !== 'undefined' && localStorage.getItem('client.order') === 'on';
  } catch {
    return false;
  }
}

/** The views of a table that are offered: all of them, but for an order while that is not ([`orderOffered`]). */
export function offered<Of extends { kind: string }>(views: Of[], order: boolean = orderOffered()): Of[] {
  return order ? views : views.filter((view) => view.kind !== 'order');
}

/** A card's own fields, which its form has a place for whatever its board is. */
export const CARD = ['title', 'body', 'status', 'assignee', 'labels', 'due'];
/**
 * The field what is asked on the card and not yet answered is kept in, by
 * what looks after the board's cards. It is shown as the question it is, where it will
 * be seen, and not as a field among the others in the card's form.
 */
export const QUESTION = 'question';
/**
 * The field what the card waits for is kept in, while it waits its turn
 * where its fleet works a limited number of cards at once. The card says it; nobody writes it, so its form has no place
 * for it.
 */
export const WAITING = 'waiting';
/**
 * The field how many times the card was sent back from review is kept in.
 * It is counted for the card; nobody writes it.
 */
export const ROUNDS = 'rounds';

/**
 * What the blueprints that look after a card keep on it for themselves:
 * who asked what is asked on it, the column it was taken from to be
 * worked, and what its agent is next to be told. Nobody writes them, and a
 * card's form has no place for them.
 */
export const KEPT = ['asker', 'taken', 'again'];

/**
 * The field a card's plan is kept in, where a fleet has somebody say how a
 * card is to be done before anybody does it. Whoever planned it writes it;
 * it is read on the card, and has no place in the card's form.
 */
export const PLAN = 'plan';

/** How a card is to be done, as whoever planned it said; nothing for one that was not planned. */
export function planned(more: Record<string, unknown> | undefined): string {
  const plan = more?.[PLAN];
  return typeof plan === 'string' ? plan.trim() : '';
}

/**
 * Whether a field is one that whatever looks after the records keeps
 * there for itself, as its table says it: left out of a view until
 * somebody shows it (`hidden`), and no news of the record when it changes
 * (`quiet`). How a card came to be where it is, which its board writes
 * with each move, is one. Nobody fills such a field in, so a form has no
 * place for it: what it says happened is in the record's history.
 */
export function keptForItself(field: Field): boolean {
  return field.hidden === true && field.quiet === true;
}

/** The fields of a record that a form of it has a place for: all but what is kept there for whatever looks after it. */
export function filled(fields: Field[]): Field[] {
  return fields.filter((field) => !keptForItself(field));
}

/**
 * What a board keeps of a card beyond a card's own, in the order a table
 * shows them: the fields its blueprint declared besides, each of which the
 * card's form has a place for, by its kind. What its table says is kept
 * for whatever looks after the cards has none, whatever it is called; the
 * names are for a board declared before a table could say so.
 */
export function extras(fields: Field[]): Field[] {
  const itsOwn = [QUESTION, WAITING, ROUNDS, PLAN, ...KEPT];
  return filled(columns(fields)).filter((field) => !CARD.includes(field.name) && !itsOwn.includes(field.name));
}

/** How many times a card was sent back from review, as the card says it; none for one that never was. */
export function sentBack(more: Record<string, unknown> | undefined): number {
  const rounds = more?.[ROUNDS];
  return typeof rounds === 'number' && rounds > 0 ? rounds : 0;
}

/** What a card waits its turn for, as the card says it; nothing for one that is not waiting its turn. */
export function waitsFor(more: Record<string, unknown> | undefined): string {
  const waits = more?.[WAITING];
  return typeof waits === 'string' ? waits : '';
}

/** What is asked on a card and not yet answered, as the card says it; nothing for one that is not waiting. */
export function asks(more: Record<string, unknown> | undefined): string {
  const asked = more?.[QUESTION];
  return typeof asked === 'string' ? asked : '';
}

/** What a column is headed by: what somebody called it, else what its table declared, else its field's name as it reads. */
export function heading(field: Partial<Field> & { name: string }): string {
  return field.label_chosen || field.label || field.name.charAt(0).toUpperCase() + field.name.slice(1).replace(/[-_]/g, ' ');
}

/** The widest a form's column of flag names is, in letters: a name longer than that wraps in it, and the switches stay near what they name. */
export const FLAG_COLUMN_MOST = 24;

/**
 * How wide the column of flag names is in a record's form, so that every
 * flag's switch stands at one place, a little past the longest of their
 * names, and never at the form's far edge: in letters of the
 * names' own size (`ch`), one more than the longest, at most
 * `FLAG_COLUMN_MOST`. Nothing where the form has no flag.
 */
export function flagColumn(fields: Pick<Field, 'name' | 'kind' | 'label_chosen'>[]): string | null {
  const longest = Math.max(0, ...fields.filter((field) => field.kind === 'flag').map((field) => heading(field).length));
  return longest === 0 ? null : `${Math.min(longest + 1, FLAG_COLUMN_MOST)}ch`;
}

/** What choosing nothing of a choice is called where it is offered: the word nothing stands for, where its table says one (`unsaid`). */
export function nothingSaid(field: Pick<Field, 'kind' | 'unsaid'>): string {
  const usual = field.kind === 'choice' ? field.unsaid?.[0] : undefined;
  return usual ? `nothing (${usual})` : 'nothing';
}

/** What is in a cell, in words: for sorting, and where nothing better can be drawn. */
export function said(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (Array.isArray(value)) return value.join(', ');
  if (typeof value === 'boolean') return value ? 'yes' : '';
  return String(value);
}

/**
 * What `record` fields can name, by the collection each names records of:
 * that collection's fields, and the records it has. One that has not been
 * read yet is not here.
 */
/** What a page that whoever looks may not read is called where a relation names it (`pagerelation.ts`). */
export const HIDDEN_PAGE = 'Hidden page';

/**
 * The rows the fields of a table name, by what each names: rows read so far, what asks for one not read yet (`want`),
 * those said not to be there (`gone`). Where `hidden`, every row whoever looks may read is there already and any
 * other is one they may not read (pages, `pagerelation.ts`): said as hidden, never by what it is called.
 */
export type Named = Record<string, { fields: Field[]; rows: Row[]; want?: (id: string) => void; gone?: ReadonlySet<string>; hidden?: boolean }>;

/**
 * What a record is known by where it is named: what the fields its table
 * says it is called by hold (`calls`, in their order: an attempt of a
 * card's A/B test is `shop-7 · quick`), else its `title`, else the first
 * text it must have, else its id.
 */
export function knownBy(row: Row, fields: Field[]): string {
  const calling = callingFields(fields);
  const called = calling.map((one) => said(row.data[one.name]).trim()).filter(Boolean);
  if (called.length > 0) return called.join(' · ');
  const field = fields.find((one) => one.name === 'title') ?? fields.find((one) => one.kind === 'text' && one.required);
  return (field && said(row.data[field.name]).trim()) || row.id;
}

/** The fields a row is called by together, in the order they are said: those that say so of themselves. */
function callingFields(fields: Field[]): Field[] {
  return fields.filter((one) => (one.calls ?? 0) > 0).sort((a, b) => a.calls! - b.calls!);
}

/**
 * The names of the fields `knownBy` says a row by: those it is called by, or where none says so, its title or the
 * first text every row has to say. A line that says a row by them need not show them again under it (card 1186).
 */
export function knownFields(fields: Field[]): string[] {
  const calling = callingFields(fields);
  if (calling.length > 0) return calling.map((one) => one.name);
  const field = fields.find((one) => one.name === 'title') ?? fields.find((one) => one.kind === 'text' && one.required);
  return field ? [field.name] : [];
}

/**
 * What a `record` field holds, as it is read: what the record it names is
 * known by, or its id and that it is `gone` when there is no such record
 * any more. `null` when it names nothing. Until what it can name has been
 * read, it is its id and nothing is said to be gone. Where the rows of
 * what it names are read only as they are named (`want`, `views/others.ts`),
 * one not read yet is asked for and is its id meanwhile, and gone once the
 * daemon says there is no such row (`gone`).
 */
export function named(field: Field, value: unknown, others: Named): { id: string; words: string; gone: boolean; hidden?: boolean; icon?: string | null } | null {
  const id = said(value);
  if (id === '') return null;
  const of = others[field.of[0] ?? ''];
  if (!of) return { id, words: id, gone: false };
  const row = of.rows.find((one) => one.id === id);
  // A page is drawn with its icon (`pagerelation.ts`).
  if (row) return of.hidden ? { id, words: knownBy(row, of.fields), gone: false, icon: said(row.data.icon) || null } : { id, words: knownBy(row, of.fields), gone: false };
  if (of.hidden) return { id, words: HIDDEN_PAGE, gone: false, hidden: true };
  if (!of.want || of.gone?.has(id)) return { id, words: id, gone: true };
  of.want(id);
  return { id, words: id, gone: false };
}

/** Whether a field names records of another table: one (`record`) or several (`records`). */
export function names(field: Field): boolean {
  return field.kind === 'record' || field.kind === 'records';
}

/** The ids a field that names records holds: the one, or each of the several. */
export function idsOf(value: unknown): string[] {
  if (Array.isArray(value)) return value.map(String).filter((id) => id !== '');
  const id = said(value);
  return id === '' ? [] : [id];
}

/** What a field that names several records holds, each as [`named`] says one. */
export function namedAll(field: Field, value: unknown, others: Named): { id: string; words: string; gone: boolean; hidden?: boolean; icon?: string | null }[] {
  return idsOf(value).flatMap((id) => named(field, id, others) ?? []);
}

/** A table whose records name records of another: which, and by which of its fields. */
export interface Naming {
  table: string;
  field: string;
}

/**
 * The tables whose records name records of the table `name`: what a row of
 * it can be opened into. A quarter names its year, so a year is opened
 * into its quarters; nothing is said anywhere but in the field that names.
 * A table that names itself is left out: its rows are all there already.
 */
export function namedBy(all: { name: string; fields: Field[] }[], name: string): Naming[] {
  return all
    .filter((table) => table.name !== name)
    .flatMap((table) => table.fields.filter((field) => names(field) && field.of[0] === name).map((field) => ({ table: table.name, field: field.name })))
    .sort((a, b) => a.table.localeCompare(b.table) || a.field.localeCompare(b.field));
}

/** The rows that name the record `id` by their field `field`, alone or among others, in the order they were made. */
export function naming(rows: Row[], field: string, id: string): Row[] {
  return rows.filter((row) => idsOf(row.data[field]).includes(id)).sort((a, b) => a.position - b.position || a.number - b.number || a.id.localeCompare(b.id));
}

/** What is heard that may change what the records other records name are known by. */
export const RENAMING = ['record.created', 'record.updated', 'record.removed', 'collection.ensured', 'project.file.changed', 'project.rescanned'];

/**
 * Whether something that happened may have changed the records of one of
 * a project's collections `names`: one of them added, changed or taken
 * away; one of the collections declared again; or a file written where
 * one of them is kept as files. A record of some other collection, or a
 * file elsewhere in the project, is nothing these name.
 */
export function renames(event: { topic: string; data?: Record<string, unknown> }, project: string, names: string[]): boolean {
  if (event.data?.project !== project) return false;
  if (event.topic.startsWith('record.')) return names.includes(String(event.data?.collection ?? ''));
  if (event.topic !== 'project.file.changed') return true;
  const path = String(event.data?.path ?? '');
  return names.some((name) => path.startsWith(`${name}/`));
}

export interface Sort {
  field: string;
  down: boolean;
}

/** What a column says, as rows are sorted by it: whether it says nothing, and what it says. */
function sortKey(row: Row, field: Field): [number, number | string] {
  const value = field.stamp ? (row as unknown as Record<string, unknown>)[field.name] : row.data[field.name];
  // A choice that says nothing stands for the one word it says it stands for (a card's priority, `normal`).
  const words = said(value) || (field.kind === 'choice' ? (field.unsaid?.[0] ?? '') : '');
  if (words === '') return [1, ''];
  if (field.kind === 'choice') return [0, field.of.indexOf(words)];
  // Words in a column of numbers stay words, after every number, as the daemon keys them.
  if (field.kind === 'number' || field.kind === 'time' || field.kind === 'duration') return [0, typeof value === 'number' ? value : words];
  // A date by when it is, a day at its start and one with its time at that time, whatever zone it was said in (card 1093).
  if (field.kind === 'date' && !Number.isNaN(Date.parse(words))) return [0, Date.parse(words)];
  return [0, words.toLowerCase()];
}

/** Numbers by their value and before any words, as the database orders them. */
function compared(a: number | string, b: number | string): number {
  if (typeof a === 'number' && typeof b === 'number') return a - b;
  if (typeof a === 'number') return -1;
  if (typeof b === 'number') return 1;
  return a.localeCompare(b);
}

/** One press on a column's heading: up, then down, then as they were. */
export function nextSort(now: Sort | null, field: string): Sort | null {
  if (now?.field !== field) return { field, down: false };
  return now.down ? null : { field, down: true };
}

/**
 * The rows in order: by a field when one is asked for, a choice in the
 * order of what can be chosen and anything else by what it says, with the
 * empty ones last either way; otherwise in the order they were added.
 */
export function sorted(rows: Row[], fields: Field[], sort: Sort | Sort[] | null): Row[] {
  const by = (Array.isArray(sort) ? sort : sort ? [sort] : []).flatMap((one) => {
    const field = fields.find((each) => each.name === one.field);
    return field ? [{ field, down: one.down }] : [];
  });
  if (by.length === 0) return [...rows].sort((a, b) => a.number - b.number);
  // Each row's keys are worked out once, not at each comparison.
  const keys = new Map(rows.map((row) => [row, by.map(({ field }) => sortKey(row, field))]));
  return [...rows].sort((a, b) => {
    for (const [nth, { down }] of by.entries()) {
      const [emptyA, valueA] = keys.get(a)![nth]!;
      const [emptyB, valueB] = keys.get(b)![nth]!;
      if (emptyA !== emptyB) return emptyA - emptyB;
      const order = compared(valueA, valueB);
      if (order !== 0) return down ? -order : order;
    }
    return a.number - b.number;
  });
}

/** A view of a table as it is kept with it: a way of laying it out, under a name. */
export interface View {
  name: string;
  kind: string;
  by: string | null;
  saved?: boolean;
  /** The fields it leaves out, by name, where it says which. */
  hides?: string[] | null;
  /** The field its records are gathered by, a band for each thing it names: for a board and an order. */
  group?: string | null;
  /** For an order: the choice whose last value says a record is done. */
  done?: string | null;
  /** What it was held to before it could be filtered by more (`viewfilter.ts`): for each field named, the things a record is to hold one of there. */
  only?: Record<string, string[]> | null;
  /** What it is filtered by: conditions a record is to meet, all of them, or groups of them joined by and or by or (`filtering.ts`, `filtergroups.ts`). */
  filter?: FilterPart[] | null;
  /** What its records are sorted by, one column after another (`viewfilter.ts`); nothing said is as they were added, or a board's `sort`. */
  sorts?: Sort[] | null;
  /** The order its columns stand in, by name: one it does not name stands after those it names, as columns always stood (`groups.ts`). */
  columns?: string[] | null;
  /** The column it is frozen up to: that one and those before it stay while the rest are scrolled sideways (`columns.ts`). */
  freezes?: string | null;
  /** The figure at the foot of a column: for each field named, which (`figures.ts`). */
  figures?: Record<string, string> | null;
  /** How wide a column is: for each field named, whole pixels at the usual size of text (`widths.ts`). */
  widths?: Record<string, number> | null;
  /** The columns whose heading is not shown, a column of buttons that its cells say enough of (`buttons.ts`). */
  unheaded?: string[] | null;
  /** Which of what every row has and nobody writes it shows; nothing said, it was made before a view could say, and is offered them (`stamps.ts`). */
  stamps?: string[] | null;
  /** For a board: what each of its columns shows of its cards, by the column's name (`lanes.ts`). */
  lanes?: Record<string, Lane> | null;
  /** For a board: the order every column shows its cards in where its own lane says none (`viewfind.ts`); nothing said is as placed. */
  sort?: Lane['sort'];
  /** How many rows a page of it shows, read a page at a time (`paging.ts`): nought is Off, and nothing said is as its reader has it. */
  pages?: number | null;
  /** What it draws laid out as a chart (`chartviews.ts`), kept however it is laid out so that it is the same chart laid out as one again. */
  chart?: ChartSaid | null;
  /** What colours its rows and cells, in order, the first a row meets colouring it (`tinting.ts`), kept however it is laid out. */
  colours?: Colouring[] | null;
  /** Who sees it: everybody who may read the table, or its owner alone (`drafts.ts`). */
  visibility?: 'shared' | 'private';
  /** Who made it, as an actor, where somebody did. */
  owner?: string | null;
  /** Laid out as a form: what it asks, and what the daemon keeps of who may send it (card 926, `formsapi.ts`). */
  form?: FormSaid | null;
}

/**
 * What a view laid out as a chart draws, by its fields' names, as the daemon keeps it (`typed::charted`): the kind of
 * chart, the column along the x axis and, where that is a date, the text column of the time of day on it, the columns
 * up the y axis, the column whose values colour its points, whether its rows are counted, and a log scale.
 */
export interface ChartSaid {
  kind?: 'bars' | 'lines' | 'scatter' | 'stacked' | null;
  x?: string | null;
  time?: string | null;
  y?: string[] | null;
  colour?: string | null;
  count?: boolean;
  log?: boolean;
  /** Where its y axis is held from and to, where it is (`chartzoom.ts`): numbers. */
  y_from?: number | null;
  y_to?: number | null;
  /** Where its x axis is held from and to: a number, or along a time a day with the time of day or not (`2026-11-22T09:30`). */
  x_from?: number | string | null;
  x_to?: number | string | null;
  /** The order of bars along words (card 1060): as the x axis has its places, or by value, the highest first. Nothing is `axis`. */
  order?: 'axis' | 'value' | null;
}

/** What one column of a board shows of its cards: those held to `only` and with `text` in them, in the order `sort` says. */
export interface Lane {
  only?: Record<string, string[]> | null;
  text?: string | null;
  sort?: 'placed' | 'newest' | 'priority' | 'due' | null;
}

/** The names of what every row has and nobody writes (`stamps.ts`, which this cannot import: it imports from here). */
const STAMPED = ['created', 'created_by', 'edited', 'edited_by'];

/** The fields a table says are left out of a view to begin with: what a new view of it leaves out. */
export function leftOutAtFirst(fields: Field[]): string[] {
  const known = titleField(fields);
  return fields.filter((field) => field.hidden && field !== known).map((field) => field.name);
}

/**
 * The fields a view leaves out, by name. It says which, or it says
 * nothing: then it leaves out what the table's fields say is left out to
 * begin with, whether it is the blueprint's own view or one somebody
 * saved before a view could say. Nobody who saved such a view chose to
 * see what a table has since come to keep for itself; one who wants it
 * turns it on, and the view then says so. What a record is known by is
 * never left out: it is what a row is opened by. Nothing here goes by
 * what a field is called.
 */
export function leftOut(view: View, fields: Field[]): string[] {
  const own = fields.filter((field) => !field.stamp);
  const known = titleField(own);
  const said = view.hides ?? leftOutAtFirst(own);
  // What every row has is left out unless the view says it shows it (`stamps.ts`), and is never among what it hides.
  const stamps = fields.filter((field) => field.stamp && !(view.stamps ?? []).includes(field.name)).map((field) => field.name);
  return [...said.filter((name) => name !== known?.name && own.some((field) => field.name === name)), ...stamps];
}

/** The fields a view shows, in the order they were given. */
export function shownIn(view: View, fields: Field[]): Field[] {
  const out = leftOut(view, fields);
  return fields.filter((field) => !out.includes(field.name));
}

/** What a view leaves out once `name` is shown in it, or is not: what is saved when a column is turned on or off. */
export function leavingOut(view: View, fields: Field[], name: string, shown: boolean): string[] {
  const own = fields.filter((field) => !field.stamp);
  const out = leftOut(view, own).filter((one) => one !== name);
  return shown ? out : [...out, name];
}

/** A view's name as it is written on its tab. */
export function titled(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1);
}

/** What a new view of this kind is called: the kind, with a number where that is taken. */
export function nameFor(kind: Layout['kind'], taken: string[]): string {
  const base = LAYOUTS.find((layout) => layout.kind === kind)?.name ?? titled(kind);
  const has = (name: string) => taken.some((one) => one.toLowerCase() === name.toLowerCase());
  for (let nth = 1; ; nth++) {
    const name = nth === 1 ? base : `${base} ${nth}`;
    if (!has(name)) return name;
  }
}

/** What a view of this kind goes by, for a table with these fields: a board by a choice, a calendar by a day. */
export function goesBy(kind: string, fields: Field[], asked?: string | null): string | null {
  if (kind === 'board') return fields.find((field) => field.kind === 'choice' && field.name === asked)?.name ?? fields.find((field) => field.kind === 'choice')?.name ?? null;
  // A study is answered by a text: the one asked for, else `answer`, else `body` (`study.ts`).
  if (kind === 'study') return fields.find((field) => field.name === asked && (field.kind === 'text' || field.kind === 'document'))?.name ?? null;
  if (kind !== 'calendar') return null;
  if (asked === 'created' || asked === 'updated') return asked;
  // A day its records are given, before the day they happened to be made.
  return fields.find((field) => field.kind === 'date' && field.name === asked)?.name ?? fields.find((field) => field.kind === 'date')?.name ?? 'created';
}

/**
 * What a view of this kind is saved with beside its name: what it goes
 * by, what its records are gathered by (a board, an order, a table and a
 * list, whose rows are then under a line for each thing), for an order which
 * choice says one is done, and what it says of its columns: the order
 * they stand in (a table, a list and a gallery, which draw a record's
 * fields side by side), which it is frozen up to, the figures at their
 * feet and how wide each is (a table alone). Each is carried over from the view being
 * changed where the kind still has a use for it; an order that says
 * nothing of its own takes what another order of the table goes by.
 */
export function goes(kind: string, fields: Field[], view: View, all: View[] = []): Carried {
  const has = (name: string | null | undefined, ...kinds: string[]) => fields.find((field) => field.name === name && kinds.includes(field.kind))?.name ?? null;
  const banded = kind === 'board' || kind === 'order' || kind === 'table' || kind === 'list' || kind === 'graph';
  const group = banded ? has(view.group, 'record', 'records', 'choice', 'actor', 'text', 'list') : null;
  // What it is held to goes with it however it is laid out, less what names a field that is gone.
  const stampHeld = (name: string) => STAMPED.includes(name) && !fields.some((field) => field.name === name);
  // What it was held to before it could be filtered by more is carried as the conditions it comes to (`viewfilter.ts`).
  const there = (name: string) => fields.some((field) => field.name === name) || STAMPED.includes(name);
  const kindOf = (name: string) => fields.find((field) => field.name === name)?.kind ?? (stampHeld(name) ? (name === 'created' || name === 'edited' ? 'time' : 'actor') : undefined);
  const conditions = retained([...(view.filter ?? []), ...fromOnly(view.only, kindOf)], (one) => there(one.field));
  const filter = conditions.length > 0 ? conditions : null;
  const sorting = sortsOf(view).filter((one) => there(one.field));
  // The order of its columns goes where a record's fields are drawn side by side in that order: a table, a list and a gallery;
  // what every row has that a view shows is among its columns.
  const shows = (name: string) => fields.some((field) => field.name === name) || (STAMPED.includes(name) && !fields.some((field) => field.name === name) && (view.stamps ?? []).includes(name));
  const order = ['table', 'list', 'gallery'].includes(kind) ? (view.columns ?? []).filter(shows) : [];
  // What it is frozen up to, the figures at its columns' feet and how wide each is are a table's alone.
  const figures = Object.entries((kind === 'table' && view.figures) || {}).filter(([name]) => shows(name));
  const widths = Object.entries((kind === 'table' && view.widths) || {}).filter(([name]) => shows(name));
  const unheaded = ((kind === 'table' && view.unheaded) || []).filter(shows);
  // What each column of a board shows of its cards goes with a board, and nowhere else.
  const lanes = kind === 'board' && view.lanes && Object.keys(view.lanes).length > 0 ? view.lanes : null;
  // And the order it shows its records in, however it is laid out: a board's order from before as the columns it comes to.
  // How many rows a page shows goes with it however it is laid out: a table's rows and a board's columns are paged alike.
  // What it draws as a chart goes with it however it is laid out, as a table keeps what it went by; and what colours
  // its rows, less the rules of a column that is gone.
  const colours = (view.colours ?? []).filter((rule) => there(rule.field) && (!rule.cell || there(rule.cell)));
  const shown = { ...(kind === 'form' && view.form ? { form: view.form } : {}), chart: view.chart ?? null, colours: colours.length > 0 ? colours : null, ...(lanes ? { lanes } : {}), ...(view.pages !== null && view.pages !== undefined ? { pages: view.pages } : {}), sorts: sorting.length > 0 ? sorting : null, sort: null, stamps: view.stamps ?? null, columns: order.length > 0 ? order : null, freezes: kind === 'table' && view.freezes && shows(view.freezes) ? view.freezes : null, figures: figures.length > 0 ? Object.fromEntries(figures) : null, widths: widths.length > 0 ? Object.fromEntries(widths) : null, ...(unheaded.length > 0 ? { unheaded } : view.unheaded ? { unheaded: null } : {}) };
  // A table, a list and a gallery go by nothing, and keep what the view went by, so that laid out as a board or a
  // calendar again it goes by what it went by before, and a round trip through a table comes back to the same view.
  const kept = ['table', 'list', 'gallery'].includes(kind) && view.by ? view.by : null;
  if (kind !== 'order') return { by: goesBy(kind, fields, view.by) ?? kept, group, done: null, only: null, filter, ...shown };
  const other = all.find((one) => one.kind === 'order');
  const by = has(view.by, 'list', 'records') ?? has(other?.by, 'list', 'records') ?? fields.find((field) => field.kind === 'records')?.name ?? null;
  return { by, group, done: has(view.done, 'choice') ?? has(other?.done, 'choice'), only: null, filter, ...shown };
}

/** What is carried over to a view as it is saved (`goes`). */
export interface Carried {
  lanes?: Record<string, Lane> | null;
  sort?: Lane['sort'];
  sorts?: Sort[] | null;
  by: string | null;
  group: string | null;
  done: string | null;
  only: Record<string, string[]> | null;
  filter?: FilterPart[] | null;
  columns: string[] | null;
  freezes: string | null;
  figures: Record<string, string> | null;
  widths: Record<string, number> | null;
  unheaded?: string[] | null;
  stamps: string[] | null;
  pages?: number | null;
  chart?: ChartSaid | null;
  colours?: Colouring[] | null;
  /** What a form asks, carried while it is laid out as one: saved without it, the daemon refuses a form (`typed::forms`). */
  form?: FormSaid | null;
}

/** What a view is saved as, beside what is carried over to it. */
export interface Saved {
  name: string;
  kind: string;
  /** What it was called, where it is called something else now. */
  was?: string;
  /** What it goes by, where a change says (a study's answer). */
  by?: string | null;
  hides?: string[];
  group?: string | null;
  only?: Record<string, string[]> | null;
  filter?: FilterPart[] | null;
  sorts?: Sort[] | null;
  columns?: string[] | null;
  freezes?: string | null;
  figures?: Record<string, string> | null;
  widths?: Record<string, number> | null;
  unheaded?: string[] | null;
  lanes?: Record<string, Lane> | null;
  sort?: Lane['sort'];
  stamps?: string[] | null;
  pages?: number | null;
  chart?: ChartSaid | null;
  colours?: Colouring[] | null;
  form?: FormSaid | null;
}

/**
 * A change to a table's views, as a function of how they stand when the
 * change is made: the view being looked at, the table's fields, and every
 * view it has. Not what the view is to be, worked out from how it was
 * drawn: two of those made in the time one takes each leave the other out
 * (`inturn.ts`).
 */
export type Change = (view: View, fields: Field[], views: View[]) => Saved;

/**
 * What is sent to save `change`, for a table with these fields and views
 * of which the one called `looking` is being looked at (the first, where
 * none is called that): what the view leaves out and what it goes by are
 * carried over, and what the change says is said over them.
 */
export function changed(fields: Field[], views: View[], looking: string | null, change: Change): Saved & Carried {
  const view = views.find((one) => one.name === looking) ?? views[0]!;
  const next = change(view, fields, views);
  return { hides: leftOut(view, fields), ...goes(next.kind, fields, view, views), ...next };
}

const two = (number: number) => String(number).padStart(2, '0');

/** A day as a date field keeps one: `2026-11-30`, where the reader is. */
export function dayString(date: Date): string {
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}

/** The day a record is on a calendar that goes by `by`, or `null` when it has none. */
export function dayOf(row: Row, by: string): string | null {
  if (by === 'created' || by === 'updated') return row[by] > 0 ? dayString(new Date(row[by])) : null;
  const day = row.data[by];
  // A day with its time is on the day it is where the reader is (card 1093).
  if (isMoment(day)) return dayString(new Date(Date.parse(day)));
  return typeof day === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(day) ? day : null;
}

/**
 * A month as a calendar draws it: whole weeks, Monday first, each day as
 * `2026-11-30`, with the days of the months either side that fill the
 * first week and the last. `month` counts from 0.
 */
export function weeksOf(year: number, month: number): string[][] {
  const first = new Date(year, month, 1);
  const before = (first.getDay() + 6) % 7;
  const days = new Date(year, month + 1, 0).getDate();
  const weeks: string[][] = [];
  for (let at = -before; at < days; at += 7) {
    weeks.push(Array.from({ length: 7 }, (_, nth) => dayString(new Date(year, month, 1 + at + nth))));
  }
  return weeks;
}
