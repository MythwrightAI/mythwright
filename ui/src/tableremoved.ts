// A table, a library or mockups of a project removed into the Trash whole
// (`DELETE /api/collections/{project}/{name}`, `trash::tabled`): who is
// offered it, and what the question asked first says, as plain values with
// their cases. The lines that offer it and the question are
// `views/tableremoved.tsx`.
//
// What goes: its rows, the history of each with what was said and attached
// on it, its columns and its views; and a library's documents, or the
// folders of mockups or of a table kept as files, out of the project's
// folder, where they are not the whole of it. Restore in the Trash gives it
// back whole where it was. The daemon refuses, in its own sentence, what
// something keeps (a table the project's settings are in, one a pipeline
// that is on fills, one another table names...), which the question says
// where it was asked.

import { covers } from './holds.ts';

/** What is known here of a table to be removed. */
export interface Removable {
  name: string;
  store: string;
  /** For a library or mockups, the folder of the project its files are in; `.` for the whole of it. */
  at?: string | null;
  /** The model its rows are held to, where the program itself reads them. */
  model?: string | null;
}

/**
 * Whether whoever holds `scopes` is offered removing `table`, as the daemon asks: what making one takes (writing the
 * project), and changing its rows and its columns. Never the board, which the project's work is given out from, nor a
 * table whose rows the program itself reads (a model's): the daemon refuses those whoever asks.
 */
export function mayRemove(scopes: string[], table: Removable): boolean {
  if (table.name === 'board' || table.model) return false;
  return ['projects:write', 'records:write', 'columns'].every((scope) => covers(scopes, scope));
}

/** The folder of its project a table keeps its rows in as files (`Collection::folder`): empty for the whole of the project, nothing for one kept in the factory's own data. */
export function folderOf(table: Removable): string | null {
  if (table.store === 'documents' || table.store === 'mockups') return table.at === '.' ? '' : (table.at ?? table.name);
  if (table.store === 'files') return table.name;
  return null;
}

/** What a table is, in a word, by how it keeps its rows. */
export function kindOf(table: Removable): 'table' | 'library' | 'mockups' {
  return table.store === 'documents' ? 'library' : table.store === 'mockups' ? 'mockups' : 'table';
}

/** What the question asks, what it says goes and how it comes back, and the button that does it. */
export interface Asked {
  heading: string;
  says: string;
  button: string;
}

/** How long it is kept, after "where it was": nothing until that is read. */
function keptFor(days: number | null | undefined): string {
  if (days === undefined) return '';
  if (days === null) return ', for as long as nobody deletes it for good';
  return days === 1 ? ', for a day' : `, for ${days} days`;
}

/**
 * The question asked before `table` (called `called`, of the project called `project`) is removed: what goes into the
 * Trash with it, that nothing shows it or is called its name while it is there, and how it comes back, as the factory
 * keeps what is deleted (`days`: nought for at once, nothing for ever, undefined while that is read).
 */
export function removalAsked(table: Removable, called: string, project: string, days: number | null | undefined): Asked {
  const kind = kindOf(table);
  const goes = {
    table: 'its rows, the history of each with what was said and attached on it, its columns and its views',
    library: 'its documents, with what was said on each',
    mockups: 'its mockups, with what was said on each',
  }[kind];
  const folder = folderOf(table);
  const files = folder === null ? '' : folder === '' ? ` Its files are the whole of ${project}'s folder, and stay where they are.` : ` Its files leave ${project}'s folder (${folder}) with it.`;
  const shown = ` Nothing shows it while it is there, and no other table of ${project} is called ${table.name}.`;
  const back = days === 0 ? ' This factory keeps nothing deleted: it cannot be given back.' : ` Restore in the Trash gives it back whole, where it was${keptFor(days)}.`;
  return { heading: `Remove ${called}?`, says: `${called} goes to the Trash with ${goes}.${files}${shown}${back}`, button: 'Remove' };
}
