// A table's dependencies as Notion has them (card 726): what a row waits on
// (a board's **Waits on**, any other table's **Blocked by**) and what it
// blocks (**Blocking**), two fields of the table each the other's reverse,
// kept in step by the daemon. Here is only what follows from them for
// whoever looks: which of what a card waits on are not done (its blockers),
// how they are said, and what moving a blocked card to Doing asks first, as
// the board says (`blocked_start`). The daemon refuses what the board
// refuses; nothing here decides it.

/** The column a card is begun in, as the fleet takes a card. */
export const BEGUN = 'doing';

/** What moving a card that is blocked to Doing does, as the board says. */
export type Start = 'allow' | 'warn' | 'refuse';

/** The choices, in order, each with what it is called and says. */
export const STARTS: { start: Start; label: string; says: string }[] = [
  { start: 'allow', label: 'Allow', says: 'It is moved, and says it waits on cards not done yet.' },
  { start: 'warn', label: 'Ask first', says: 'Whoever moves it here is asked first.' },
  { start: 'refuse', label: 'Refuse', says: 'It is not moved until what it waits on is done, by anybody, the fleet included.' },
];

/** A table's dependencies, by its fields' names, and what moving a blocked card does. */
export interface Depends {
  by: string;
  blocking: string;
  start: Start;
}

/** The dependencies of a table with these fields: none where it has none. */
export function dependsOf(fields: { name: string; depends?: boolean; reverse?: string; blocked_start?: string }[]): Depends | null {
  const by = fields.find((field) => field.depends && field.reverse);
  if (!by?.reverse) return null;
  const start: Start = by.blocked_start === 'warn' || by.blocked_start === 'refuse' ? by.blocked_start : 'allow';
  return { by: by.name, blocking: by.reverse, start };
}

/** The ids a cell names: a list of them, one, or none. */
export function namedIn(value: unknown): string[] {
  if (Array.isArray(value)) return value.filter((one): one is string => typeof one === 'string' && one !== '');
  return typeof value === 'string' && value !== '' ? [value] : [];
}

/** One of what a card waits on that is not done: its id, title and column. */
export interface Blocker {
  id: string;
  title: string;
  column: string;
}

/**
 * The cards `more` says it waits on (in the field `depends` says) that are not done, `done` being the column a card is
 * done in and `known` what is known of each by its id (of another board, whether it is done in its own). One not known
 * (gone, not read, or of a board the person may not read) is not listed here.
 */
export function blockersOf(more: Record<string, unknown> | undefined, depends: Depends | null, known: (id: string) => { title: string; column: string; done?: boolean } | undefined, done: string | undefined): Blocker[] {
  if (!depends) return [];
  return namedIn(more?.[depends.by]).flatMap((id) => {
    const one = known(id);
    // One of another board says whether it is done in its own board's last column (`crossboard.ts`).
    return one && !(one.done ?? one.column === done) ? [{ id, title: one.title, column: one.column }] : [];
  });
}

/** The blockers said in a line: `shop-2 Write the API (doing)`, each. */
export function blockersSaid(blockers: Blocker[]): string {
  return blockers.map((one) => `${one.id} ${one.title} (${one.column})`).join(', ');
}

/**
 * What moving a card from `from` to `to` asks of whoever moves it: nothing (`go`), to be asked first (`ask`, where the
 * board says `warn`), or to be told after that it was begun blocked (`tell`, the usual). Where the board refuses, the
 * move goes to the daemon, which refuses it with a sentence naming the blockers.
 */
export function beginning(depends: Depends | null, from: string, to: string, blockers: Blocker[]): 'go' | 'ask' | 'tell' {
  if (!depends || from === to || to !== BEGUN || blockers.length === 0) return 'go';
  if (depends.start === 'warn') return 'ask';
  return depends.start === 'allow' ? 'tell' : 'go';
}

/** What a card begun while it is blocked is told: said after the move, as a notice. */
export function begunSaid(card: string, blockers: Blocker[]): string {
  return `${card} was moved to ${BEGUN} while it waits on ${blockersSaid(blockers)}, not done yet.`;
}
