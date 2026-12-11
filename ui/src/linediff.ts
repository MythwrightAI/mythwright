// What changed between two texts line by line, as a code review shows it:
// each line kept, taken out or put in, with its number in the older text and
// in the newer, the words that changed marked inside a line taken out and the
// line put in its place, and long runs of kept lines folded away round the
// changes. The steps are those of `worddiff.ts` (Myers' fewest changes), run
// over lines, and over the words of a pair of lines after; what draws them is
// `views/linediff.tsx`. Plain values only, so that its tests can read it.

import { MOST_LINES, MOST_WORDS, piecesOf, steps, wordsOf } from './worddiff.ts';
import type { Piece } from './worddiff.ts';

/** A line of the difference: kept, taken out or put in; its number on each side it is on; and its words, those that changed marked. */
export interface DiffLine {
  kind: 'same' | 'removed' | 'added';
  older: number | null;
  newer: number | null;
  /** The line's words: `same` where nothing is marked, `removed` or `added` where a word changed. */
  pieces: Piece[];
}

/** Kept lines folded away, opened by a press. */
export interface Fold {
  kind: 'fold';
  lines: DiffLine[];
}

/** A text's lines, without their ends; a text that ends its last line has no empty line after it. */
export function linesIn(text: string): string[] {
  if (text === '') return [];
  const lines = text.split('\n');
  if (lines.at(-1) === '') lines.pop();
  return lines;
}

/** Whether a text is more than one line, which is when it is shown as a difference rather than one value beside another. */
export const isLong = (text: string): boolean => linesIn(text).length > 1;

/** The words of a line taken out and of the line put in its place, marked where they differ; or nothing where they share no word worth saying. */
function marked(removed: string, added: string): { removed: Piece[]; added: Piece[] } | null {
  const words = piecesOf(wordsOf(removed), wordsOf(added), MOST_WORDS);
  // What is in common that is only the room between words and marks says nothing: the line changed whole.
  if (!words.some((piece) => piece.kind === 'same' && /[\p{L}\p{N}]/u.test(piece.text))) return null;
  return {
    removed: words.filter((piece) => piece.kind !== 'added'),
    added: words.filter((piece) => piece.kind !== 'removed'),
  };
}

/** A run of change as a review reads it: the lines taken out, then those put in, the nth of each paired for its words. */
function paired(removed: DiffLine[], added: DiffLine[]): DiffLine[] {
  for (let at = 0; at < Math.min(removed.length, added.length); at += 1) {
    const words = marked(removed[at]!.pieces[0]!.text, added[at]!.pieces[0]!.text);
    if (!words) continue;
    removed[at]!.pieces = words.removed;
    added[at]!.pieces = words.added;
  }
  return [...removed, ...added];
}

/**
 * The lines of the difference from `older` to `newer`, in the order a review
 * reads them: in each run of change, the lines taken out first and those put
 * in after, the nth taken out paired with the nth put in for its words.
 * Two texts too far apart to step through are the one taken out whole and
 * the other put in whole.
 */
export function linesDiff(older: string, newer: string): DiffLine[] {
  const was = linesIn(older);
  const now = linesIn(newer);
  const said = steps(was, now, MOST_LINES) ?? [...was.map(() => '-' as const), ...now.map(() => '+' as const)];
  const out: DiffLine[] = [];
  let x = 0;
  let y = 0;
  let removed: DiffLine[] = [];
  let added: DiffLine[] = [];
  const flush = () => {
    out.push(...paired(removed, added));
    removed = [];
    added = [];
  };
  for (const step of said) {
    if (step === '=') {
      flush();
      out.push({ kind: 'same', older: x + 1, newer: y + 1, pieces: [{ kind: 'same', text: was[x]! }] });
      x += 1;
      y += 1;
    } else if (step === '-') {
      removed.push({ kind: 'removed', older: x + 1, newer: null, pieces: [{ kind: 'same', text: was[x]! }] });
      x += 1;
    } else {
      added.push({ kind: 'added', older: null, newer: y + 1, pieces: [{ kind: 'same', text: now[y]! }] });
      y += 1;
    }
  }
  flush();
  return out;
}

/**
 * The lines with each run of kept lines longer than `around` on either side
 * of a change folded away, `around` kept next to each change; a fold of a
 * single line is no shorter than the line, so it is shown instead. Where
 * nothing changed, nothing is folded.
 */
export function folded(lines: readonly DiffLine[], around = 3): (DiffLine | Fold)[] {
  if (!lines.some((line) => line.kind !== 'same')) return [...lines];
  const out: (DiffLine | Fold)[] = [];
  let at = 0;
  while (at < lines.length) {
    if (lines[at]!.kind !== 'same') {
      out.push(lines[at]!);
      at += 1;
      continue;
    }
    let end = at;
    while (end < lines.length && lines[end]!.kind === 'same') end += 1;
    const run = lines.slice(at, end);
    const before = at === 0 ? 0 : around;
    const after = end === lines.length ? 0 : around;
    if (run.length - before - after < 2) out.push(...run);
    else out.push(...run.slice(0, before), { kind: 'fold', lines: run.slice(before, run.length - after) }, ...run.slice(run.length - after));
    at = end;
  }
  return out;
}

/** How many lines were put in and taken out, as said above a difference. */
export function linesCounted(lines: readonly DiffLine[]): { added: number; removed: number } {
  return {
    added: lines.filter((line) => line.kind === 'added').length,
    removed: lines.filter((line) => line.kind === 'removed').length,
  };
}

/** How many lines a difference put in and took out, as said beside it. */
export function linesSaid(lines: readonly DiffLine[]): string {
  const { added, removed } = linesCounted(lines);
  return `+${added} −${removed} ${added + removed === 1 ? 'line' : 'lines'}`;
}

/** What the folded lines come to, as the press that opens them says it. */
export const foldSaid = (fold: Fold): string => (fold.lines.length === 1 ? '1 unchanged line' : `${fold.lines.length} unchanged lines`);

/** A line of a patch that is not a line of either text: where a piece of it begins (`@@ -1,4 +1,5 @@`), or which file each side is (`---`, `+++`). */
export interface PatchHead {
  kind: 'hunk' | 'file';
  text: string;
}

/** Whether a line of a patch is one of its heads, not a line of either text. */
export const isHead = (line: DiffLine | Fold | PatchHead): line is PatchHead => line.kind === 'hunk' || line.kind === 'file';

const HUNK = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/;

/**
 * A unified diff as it is written (what `git diff` prints, and a block of
 * code in the language `diff`), read as the lines a review draws: each
 * line kept, taken out or put in, numbered from where its piece says it
 * begins, the words of a line taken out and the line put in its place
 * marked, and the heads of pieces and files as they are. A patch with no
 * head is numbered from its first line. What git says of a missing last
 * end of line (`\ No newline at end of file`) is no line of either text.
 */
export function patchLines(patch: string): (DiffLine | PatchHead)[] {
  const out: (DiffLine | PatchHead)[] = [];
  let x = 1;
  let y = 1;
  let removed: DiffLine[] = [];
  let added: DiffLine[] = [];
  const flush = () => {
    out.push(...paired(removed, added));
    removed = [];
    added = [];
  };
  const lines = linesIn(patch);
  for (let at = 0; at < lines.length; at += 1) {
    const line = lines[at]!;
    const hunk = HUNK.exec(line);
    // A file's head is the pair `---` then `+++`; a line taken out that only begins `---` is a line.
    const file = (line.startsWith('--- ') && lines[at + 1]?.startsWith('+++ ')) || (line.startsWith('+++ ') && lines[at - 1]?.startsWith('--- '));
    if (hunk || file || /^diff |^index |^(new|deleted) file mode /.test(line)) {
      flush();
      out.push({ kind: hunk ? 'hunk' : 'file', text: line });
      if (hunk) [x, y] = [Number(hunk[1]), Number(hunk[2])];
    } else if (line.startsWith('\\')) {
      continue;
    } else if (line.startsWith('-')) {
      removed.push({ kind: 'removed', older: x, newer: null, pieces: [{ kind: 'same', text: line.slice(1) }] });
      x += 1;
    } else if (line.startsWith('+')) {
      added.push({ kind: 'added', older: null, newer: y, pieces: [{ kind: 'same', text: line.slice(1) }] });
      y += 1;
    } else {
      flush();
      out.push({ kind: 'same', older: x, newer: y, pieces: [{ kind: 'same', text: line.startsWith(' ') ? line.slice(1) : line }] });
      x += 1;
      y += 1;
    }
  }
  flush();
  return out;
}

/** A text as its lines are best compared: JSON laid out a key a line, as a file of it is written; anything else as it is. */
export function laidOut(text: string): string {
  try {
    return `${JSON.stringify(JSON.parse(text), null, 2)}\n`;
  } catch {
    return text;
  }
}
