// A table whose rows are not written by hand.
//
// A table may say its rows are written only by the commands and
// blueprints that keep it (`by_hand: false`, where its blueprint declares
// it; `by_hand_chosen: false`, where somebody who may change its columns
// said so from its Details, as of a table made from the side panel): a row for each heavy run of a script, each simulation scenario,
// each deploy. Somebody who looks at it reads those rows; adding one here,
// or changing what one says, would be making up a run that never ran. So
// the page offers nothing that writes a row or what the rows are made of,
// and goes on offering everything that is how somebody looks at a table
// (sorting, holding the view to some rows, gathering them, a figure at a
// column's foot, freezing, widths, leaving a column out, saved views),
// and opening a row to read it, its values as words (`views/readfield.tsx`),
// and to talk about it: its comments, history and attachments are as any
// row's. A row is not taken away here either: what happened stays what
// happened, and what keeps the table takes away what it no longer has (a
// file kept in sync). The daemon holds it too: every door that writes a
// record (a route, `mw record`, an action) refuses a row written by
// anybody but what keeps the table, and a wrong row is mended by a
// deliberate act from `mw` or the API (`--override`, `typed::kept`), which
// this page does not offer. This holds nothing of the page, so that its
// tests can read it.

/** As much of a table as this goes by. */
export interface Written {
  /** `false` where its rows are written only by what keeps it; nothing, where they are written by hand too. */
  by_hand?: boolean | null;
  /** `false` where somebody said so of it; nothing otherwise. What is declared stands over it. */
  by_hand_chosen?: boolean | null;
}

/** What of a table the page offers to be done by hand, whoever may do it: what they hold is asked beside this. */
export interface Offered {
  /** A new row: the head's button, the table's last line, and the line a layout writes one in. */
  adds: boolean;
  /** A cell changed where it is, a field of a row's form, a row carried to another column or another day. */
  changes: boolean;
  /** The columns themselves: added, retyped, what a choice offers, copied, taken away and called something else. */
  columns: boolean;
  /** A CSV file read in, which adds and changes rows. */
  readsIn: boolean;
  /** A row taken away to the Trash, from its form: of a table people write, never of one what keeps it writes. */
  removes: boolean;
}

/** Whether people write the rows of `table` by hand: unless its blueprint, or somebody, says they do not. A daemon from before says nothing, and they do. */
export function byHand(table: Written | null | undefined): boolean {
  return table?.by_hand !== false && table?.by_hand_chosen !== false;
}

/** The words of the Details line that says who writes the rows, and of each of its two choices. */
export const WRITTEN_BY = 'Rows written by';
export const BY_PEOPLE = 'People';
export const BY_KEEPER = 'What keeps it';

/** Why a table's rows cannot be said to be written by hand: its blueprint declares that they are not, for as long as it does. */
export const DECLARED_KEPT = 'Its blueprint declares that its rows are written by what keeps it; it is said otherwise where the blueprint declares the table.';

/**
 * The two choices of who writes the rows of `table`, each whether it is how things are and why it cannot be chosen,
 * where it cannot: a table its blueprint declares kept is not written by people while it is so declared, as the
 * daemon refuses it (`studio::byhand`).
 */
export function writtenChoices(table: Written): { by_hand: boolean; label: string; chosen: boolean; closed?: string }[] {
  const hand = byHand(table);
  const people = { by_hand: true, label: BY_PEOPLE, chosen: hand };
  return [table.by_hand === false ? { ...people, closed: DECLARED_KEPT } : people, { by_hand: false, label: BY_KEEPER, chosen: !hand }];
}

/** The table as it is once `by_hand` is said of it, as the daemon then says it: a choice that comes to what is declared is no choice. */
export function switched<T extends Written>(table: T, by_hand: boolean): T {
  return { ...table, by_hand_chosen: by_hand ? null : table.by_hand === false ? (table.by_hand_chosen ?? null) : false };
}

/** What of `table` is offered to be done by hand. */
export function offered(table: Written | null | undefined): Offered {
  const hand = byHand(table);
  return { adds: hand, changes: hand, columns: hand, readsIn: hand, removes: hand };
}

/** The few faint words at the head of such a table, beside how many rows it has. */
export const KEPT_WORDS = 'written by what keeps it';

/** What is said of such a table where somebody points at those words, and under a row's form: why nothing here writes. */
export const KEPT_SAID = 'Its rows are written by the commands and blueprints that keep it, and are read here: nothing here adds a row, changes one or changes its columns. What keeps it says so.';

/** The same of a table somebody said so of, which its Details say back. */
export const CHOSEN_SAID = 'Its rows are written by the commands and blueprints that keep it, and are read here: nothing here adds a row, changes one or changes its columns. Somebody said so in its Settings, under Rows written by.';

/** Why nothing writes the rows of a table that is not written by hand, by what said so. */
function why(table: Written | null | undefined): string {
  return table?.by_hand === false ? KEPT_SAID : CHOSEN_SAID;
}

/** The words at a table's head that say so, and what they say where they are pointed at; nothing, for a table written by hand. */
export function keptSaid(table: Written | null | undefined): { words: string; more: string } | null {
  return byHand(table) ? null : { words: KEPT_WORDS, more: why(table) };
}

/** Why a field of a row's form is closed, for every field of such a table; nothing, for a table written by hand. */
export function closedWhy(table: Written | null | undefined): string | null {
  return byHand(table) ? null : why(table);
}
