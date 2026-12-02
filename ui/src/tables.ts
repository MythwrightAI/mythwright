// A table, as it is written in text: a line of its headings with pipes
// between them, a line of dashes under it, and a line for each row.
//
//   | Practice   | Minutes | Studies |
//   |:-----------|:-------:|--------:|
//   | [Breath](topic:@-topics-4) | 10 | 12 |
//
// A colon at the left of a column's dashes sets its words at the left, at
// both ends in the middle, and at the right alone at the right, as numbers
// are. A cell holds what a line holds (`prose.ts` reads it so); a pipe that
// is a cell's own is written `\|`. The table ends at an empty line or at a
// line with no pipe in it. A line of headings and the line of dashes under
// it must have as many cells as each other; a row with fewer has empty ones
// at its end, and one with more loses those past the last heading.
//
// It is read here alone, for both the page (`prose.ts`) and the block
// editor (`write/markdown.ts`), which keeps it as the text it was written
// as, so that what one draws as a table the other keeps as one.

/** Where a column's words stand: as the language's usual, or at the left, the middle or the right. */
export type Align = 'left' | 'center' | 'right' | null;

/** A table as written: its columns' alignments and headings, its rows' cells as text, and how many lines it took. */
export interface TableText {
  align: Align[];
  head: string[];
  rows: string[][];
  lines: number;
}

/** A pipe not written as `\|`. */
const PIPE = /(?<!\\)\|/;
const DELIMITER = /^:?-+:?$/;

/** The cells of a line of a table, each trimmed and with its `\|` read as a pipe; nothing where the line has no pipe of a table. */
export function cellsOf(line: string): string[] | null {
  if (/^ {4}/.test(line) || !PIPE.test(line)) return null;
  let inner = line.trim();
  if (inner.startsWith('|')) inner = inner.slice(1);
  if (/(?<!\\)\|$/.test(inner)) inner = inner.slice(0, -1);
  return inner.split(PIPE).map((cell) => cell.trim().replace(/\\\|/g, '|'));
}

/** Where a column's words stand, by the colons of its dashes. */
function alignOf(dashes: string): Align {
  const left = dashes.startsWith(':');
  const right = dashes.endsWith(':');
  return left && right ? 'center' : right ? 'right' : left ? 'left' : null;
}

/** The table that begins at line `at` of `lines`, or nothing where none does. */
export function tableAt(lines: readonly string[], at: number): TableText | null {
  const head = cellsOf(lines[at] ?? '');
  const dashes = cellsOf(lines[at + 1] ?? '');
  if (!head || !dashes || head.length !== dashes.length || !dashes.every((cell) => DELIMITER.test(cell))) return null;
  const rows: string[][] = [];
  let next = at + 2;
  for (; next < lines.length; next++) {
    const line = lines[next]!;
    const cells = line.trim() === '' ? null : cellsOf(line);
    if (!cells) break;
    rows.push(head.map((_, column) => cells[column] ?? ''));
  }
  return { align: dashes.map(alignOf), head, rows, lines: next - at };
}

/**
 * Where the words of a cell begin in a table's text, by its line (0 the headings, 2 the first row) and its column:
 * where a press on a cell of the table drawn puts the caret in its text. The line's end where it has no such cell,
 * and the text's end past its last line.
 */
export function cellStart(text: string, line: number, column: number): number {
  const lines = text.split('\n');
  if (line < 0 || line >= lines.length) return text.length;
  const before = lines.slice(0, line).reduce((sum, one) => sum + one.length + 1, 0);
  const said = lines[line]!;
  let at = said.search(/\S/);
  if (at < 0) return before + said.length;
  if (said[at] === '|') at += 1;
  for (let cell = 0; cell < column; cell++) {
    const next = said.slice(at).search(/(?<!\\)\|/);
    if (next < 0) return before + said.length;
    at += next + 1;
  }
  while (said[at] === ' ') at += 1;
  return before + Math.min(at, said.length);
}

/**
 * A table's text, written again from its words: its headings, a line of dashes, a line for each row, a cell's own
 * pipe written `\|`. What a table read shows in its place where it could not be drawn (`views/heldapart.tsx`), the
 * text it was read from being no longer at hand there; a cell's marks are its words.
 */
export function tableWritten(head: readonly string[], rows: readonly (readonly string[])[]): string {
  const line = (cells: readonly string[]) => `| ${cells.map((cell) => cell.replace(/\|/g, '\\|')).join(' | ')} |`;
  return [line(head), line(head.map(() => '---')), ...rows.map(line)].join('\n');
}
