// Where Vim's motions go and what its text objects cover, on text as lines:
// the pure part of Vim mode (`vim.ts` is the machine of modes and keys over
// it). A box written in is lines to it: a page's editor gives each of its
// blocks as a line, the composer its lines of text. Positions are a line
// and a column in it; the end of a span is the column after its last
// letter, as a selection's end is.

/** A place in the lines: which line, and the column in it. */
export interface Pos {
  line: number;
  col: number;
}

/** What a motion covers when an operator is given it: up to where it goes, that letter too, or whole lines. */
export type Reach = 'exclusive' | 'inclusive' | 'linewise';

/** What is covered: from `from` up to `to` (the column after the last letter), or the lines from `from.line` to `to.line` whole. */
export interface Span {
  from: Pos;
  to: Pos;
  linewise: boolean;
}

/** A motion as it is typed: its key, and the letter `f` and `t` look for. */
export interface Motion {
  key: string;
  char?: string;
}

/** The last `f`, `F`, `t` or `T`, which `;` and `,` look for again. */
export interface Found {
  key: 'f' | 'F' | 't' | 'T';
  char: string;
}

export const before = (a: Pos, b: Pos): boolean => a.line < b.line || (a.line === b.line && a.col < b.col);
export const same = (a: Pos, b: Pos): boolean => a.line === b.line && a.col === b.col;
const pos = (line: number, col: number): Pos => ({ line, col });

/** Where a cursor may stand in Normal mode: on a letter of the line, or at its start where it is empty. */
export function clamped(lines: readonly string[], at: Pos): Pos {
  const line = Math.max(0, Math.min(at.line, lines.length - 1));
  const length = lines[line]?.length ?? 0;
  return pos(line, Math.max(0, Math.min(at.col, length - 1)));
}

/** The first letter of a line that is no space: where `^`, `I` and a line's motions stand. */
export function firstWritten(line: string): number {
  const at = line.search(/\S/);
  return at === -1 ? Math.max(0, line.length - 1) : at;
}

/** What kind of letter: 0 a space (a line's end too), 1 a word's (letters, figures, `_`), 2 any other sign; where `big`, every letter that is no space is 1. */
function kind(letter: string | undefined, big: boolean): 0 | 1 | 2 {
  if (letter === undefined || letter === '\n' || /\s/.test(letter)) return 0;
  if (big) return 1;
  return /[\p{L}\p{N}_]/u.test(letter) ? 1 : 2;
}

/** The lines as one text, a newline between each, and the way between a position and its place in it. */
function flat(lines: readonly string[]) {
  const text = lines.join('\n');
  const starts: number[] = [];
  let at = 0;
  for (const line of lines) {
    starts.push(at);
    at += line.length + 1;
  }
  const offset = (p: Pos) => (starts[p.line] ?? 0) + p.col;
  const back = (o: number): Pos => {
    let line = 0;
    while (line + 1 < starts.length && starts[line + 1]! <= o) line++;
    return pos(line, o - starts[line]!);
  };
  // An empty line is a word of its own to `w` and `b`, as it is in Vim.
  const emptyAt = (o: number) => (o === 0 || text[o - 1] === '\n') && (o === text.length || text[o] === '\n');
  return { text, offset, back, emptyAt };
}

/** Where `w` (or `W`) goes from `at`: the start of the next word, or the end of the text. */
function wordOn(lines: readonly string[], at: Pos, big: boolean): Pos {
  const { text, offset, back, emptyAt } = flat(lines);
  let o = offset(at);
  const was = kind(text[o], big);
  if (was !== 0) while (o < text.length && kind(text[o], big) === was) o++;
  while (o < text.length && kind(text[o], big) === 0) {
    if (text[o] === '\n' && emptyAt(o + 1) && o + 1 < text.length) return back(o + 1);
    o++;
  }
  return back(o);
}

/** The last letter of the word `at` is in, on its line: where `cw` changes up to. */
export function wordEnd(lines: readonly string[], at: Pos, big: boolean): Pos {
  const line = lines[at.line] ?? '';
  const was = kind(line[at.col], big);
  let col = at.col;
  while (col + 1 < line.length && kind(line[col + 1], big) === was) col++;
  return pos(at.line, col);
}

/** Where `e` (or `E`) goes: the end of this word, or of the next where it is at the end already. */
function endOn(lines: readonly string[], at: Pos, big: boolean): Pos {
  const { text, offset, back } = flat(lines);
  let o = offset(at) + 1;
  while (o < text.length && kind(text[o], big) === 0) o++;
  if (o >= text.length) return back(Math.max(0, text.length - 1));
  const was = kind(text[o], big);
  while (o + 1 < text.length && kind(text[o + 1], big) === was) o++;
  return back(o);
}

/** Where `b` (or `B`) goes: the start of this word, or of the one before where it is at the start already. */
function wordBack(lines: readonly string[], at: Pos, big: boolean): Pos {
  const { text, offset, back, emptyAt } = flat(lines);
  let o = offset(at) - 1;
  while (o > 0 && kind(text[o], big) === 0) {
    if (emptyAt(o)) return back(o);
    o--;
  }
  if (o <= 0) return back(0);
  const was = kind(text[o], big);
  while (o > 0 && kind(text[o - 1], big) === was) o--;
  return back(o);
}

/** Where `ge` goes: the end of the word before. */
function endBack(lines: readonly string[], at: Pos, big: boolean): Pos {
  const { text, offset, back } = flat(lines);
  let o = offset(at);
  const was = kind(text[o], big);
  if (was !== 0) while (o > 0 && kind(text[o], big) === was) o--;
  while (o > 0 && kind(text[o], big) === 0) o--;
  return back(o);
}

/**
 * Where `}` (forward) or `{` goes. Where lines are blocks (a page's editor), each line is a paragraph of its own:
 * `}` goes to the end of this one, or of the next where it is there already, which is where Vim's `}` stands for
 * what it deletes. Where they are lines of text, as in Vim: the next or last empty line, or the end or start.
 */
function paragraph(lines: readonly string[], at: Pos, forward: boolean, blocks: boolean): Pos {
  if (blocks) {
    const length = lines[at.line]!.length;
    if (forward) return at.col < length || at.line === lines.length - 1 ? pos(at.line, length) : pos(at.line + 1, lines[at.line + 1]!.length);
    return at.col > 0 || at.line === 0 ? pos(at.line, 0) : pos(at.line - 1, 0);
  }
  let line = at.line;
  const step = forward ? 1 : -1;
  // Off the empty lines it is on first, then on to the next empty one.
  while (line + step >= 0 && line + step < lines.length && lines[line]!.trim() === '') line += step;
  while (line + step >= 0 && line + step < lines.length) {
    line += step;
    if (lines[line]!.trim() === '') return pos(line, 0);
  }
  return forward ? pos(line, lines[line]!.length) : pos(0, 0);
}

/** Where looking along the line for `char` goes (`f`, `F`, `t`, `T`); null where it is not there. */
function findInLine(line: string, col: number, found: Found, again: boolean): number | null {
  const forward = found.key === 'f' || found.key === 't';
  const till = found.key === 't' || found.key === 'T';
  // `t` again from just before what it found would find it again: it looks from one further.
  let from = col + (forward ? 1 : -1) + (again && till ? (forward ? 1 : -1) : 0);
  for (; from >= 0 && from < line.length; from += forward ? 1 : -1) {
    if (line[from] === found.char) return till ? from + (forward ? -1 : 1) : from;
  }
  return null;
}

export interface MotionContext {
  lines: readonly string[];
  /** The column `j` and `k` keep to, as the cursor goes over shorter lines; Infinity after `$`. */
  want: number;
  /** Whether each line is a block of a page (`}`, `{`). */
  blocks: boolean;
  /** The last `f`, `F`, `t` or `T`. */
  found: Found | null;
  /** How many lines half a screen is, for Ctrl and D or U. */
  half: number;
}

/** Where a motion goes from `at`, `count` times over, and what it covers; null where it goes nowhere (an `f` not found). */
export function moved(context: MotionContext, at: Pos, motion: Motion, count: number): { to: Pos; reach: Reach; want?: number; found?: Found } | null {
  const { lines } = context;
  const last = lines.length - 1;
  const lineOf = (line: number) => lines[line] ?? '';
  const times = (go: (from: Pos) => Pos) => {
    let to = at;
    for (let n = 0; n < count; n++) to = go(to);
    return to;
  };
  const down = (rows: number) => {
    const line = Math.max(0, Math.min(last, at.line + rows));
    const col = Math.min(context.want === Infinity ? lineOf(line).length : context.want, Math.max(0, lineOf(line).length - 1));
    return { to: pos(line, Math.max(0, col)), reach: 'linewise' as const };
  };
  switch (motion.key) {
    case 'h':
    case 'left':
    case 'backspace':
      return { to: pos(at.line, Math.max(0, at.col - count)), reach: 'exclusive' };
    case 'l':
    case 'right':
    case ' ':
      // Past the last letter only as far as an operator needs to take it in.
      return { to: pos(at.line, Math.min(lineOf(at.line).length, at.col + count)), reach: 'exclusive' };
    case 'j':
    case 'down':
      return down(count);
    case 'k':
    case 'up':
      return down(-count);
    case 'enter':
    case '+': {
      const line = Math.min(last, at.line + count);
      return { to: pos(line, firstWritten(lineOf(line))), reach: 'linewise' };
    }
    case '-': {
      const line = Math.max(0, at.line - count);
      return { to: pos(line, firstWritten(lineOf(line))), reach: 'linewise' };
    }
    case 'w':
    case 'W':
      return { to: times((from) => wordOn(lines, from, motion.key === 'W')), reach: 'exclusive' };
    case 'b':
    case 'B':
      return { to: times((from) => wordBack(lines, from, motion.key === 'B')), reach: 'exclusive' };
    case 'e':
    case 'E':
      return { to: times((from) => endOn(lines, from, motion.key === 'E')), reach: 'inclusive' };
    case 'ge':
    case 'gE':
      return { to: times((from) => endBack(lines, from, motion.key === 'gE')), reach: 'inclusive' };
    case '0':
      return { to: pos(at.line, 0), reach: 'exclusive', want: 0 };
    case '^':
      return { to: pos(at.line, firstWritten(lineOf(at.line))), reach: 'exclusive' };
    case '$': {
      const line = Math.min(last, at.line + count - 1);
      return { to: pos(line, Math.max(0, lineOf(line).length - 1)), reach: 'inclusive', want: Infinity };
    }
    case 'gg':
    case 'G': {
      const line = motion.key === 'G' && count === 0 ? last : Math.max(0, Math.min(last, (count || 1) - 1));
      return { to: pos(line, firstWritten(lineOf(line))), reach: 'linewise' };
    }
    case '}':
    case '{':
      return { to: times((from) => paragraph(lines, from, motion.key === '}', context.blocks)), reach: 'exclusive' };
    case 'ctrl+d':
      return down(context.half * count);
    case 'ctrl+u':
      return down(-context.half * count);
    case 'f':
    case 'F':
    case 't':
    case 'T':
    case ';':
    case ',': {
      let found: Found | null = motion.char ? { key: motion.key as Found['key'], char: motion.char } : context.found;
      if (!found) return null;
      if (motion.key === ',') found = { ...found, key: ({ f: 'F', F: 'f', t: 'T', T: 't' } as const)[found.key] };
      let col: number | null = at.col;
      for (let n = 0; n < count && col !== null; n++) col = findInLine(lineOf(at.line), col, found, !motion.char);
      if (col === null) return null;
      const forward = found.key === 'f' || found.key === 't';
      return { to: pos(at.line, col), reach: forward ? 'inclusive' : 'exclusive', found: motion.char ? found : undefined };
    }
    default:
      return null;
  }
}

/** The keys a motion begins with, where it is one key or begins one (`g` and `f` wait for the next). */
export const MOTION_KEYS = new Set(['h', 'j', 'k', 'l', 'left', 'right', 'up', 'down', 'backspace', ' ', 'enter', '+', '-', 'w', 'W', 'b', 'B', 'e', 'E', '0', '^', '$', 'G', '}', '{', ';', ',', 'ctrl+d', 'ctrl+u']);
export const FINDING = new Set(['f', 'F', 't', 'T']);
export const AFTER_G = new Set(['g', 'e', 'E']);

/** What a motion from `from` to `to` covers given to an operator. */
export function spanned(lines: readonly string[], from: Pos, to: Pos, reach: Reach): Span {
  const [a, b] = before(to, from) ? [to, from] : [from, to];
  if (reach === 'linewise') return { from: pos(a.line, 0), to: pos(b.line, lines[b.line]?.length ?? 0), linewise: true };
  if (reach === 'inclusive') return { from: a, to: pos(b.line, Math.min(b.col + 1, lines[b.line]?.length ?? 0)), linewise: false };
  // An exclusive motion that ends at the start of a later line ends at the end of the line before it instead (`dw` on a line's last word).
  if (b.col === 0 && b.line > a.line) return { from: a, to: pos(b.line - 1, lines[b.line - 1]!.length), linewise: false };
  return { from: a, to: b, linewise: false };
}

const PAIRS: Record<string, [string, string]> = { '(': ['(', ')'], ')': ['(', ')'], b: ['(', ')'], '[': ['[', ']'], ']': ['[', ']'], '{': ['{', '}'], '}': ['{', '}'], B: ['{', '}'], '<': ['<', '>'], '>': ['<', '>'] };
export const OBJECTS = new Set(['w', 'W', '"', "'", '`', ...Object.keys(PAIRS)]);

/** What a text object (`iw`, `aw`, `i"`, `a(`) covers about `at`, on its line; null where there is none. */
export function objectOf(lines: readonly string[], at: Pos, inner: boolean, what: string, count = 1): Span | null {
  const line = lines[at.line] ?? '';
  const span = (from: number, to: number): Span => ({ from: pos(at.line, from), to: pos(at.line, to), linewise: false });
  if (what === 'w' || what === 'W') {
    if (line.length === 0) return span(0, 0);
    const big = what === 'W';
    let from = at.col;
    let to = at.col;
    const run = () => {
      const was = kind(line[to], big);
      while (to < line.length && kind(line[to], big) === was) to++;
    };
    const was = kind(line[from], big);
    while (from > 0 && kind(line[from - 1], big) === was) from--;
    for (let n = 0; n < count; n++) {
      run();
      // `aw` takes the spaces after the word, or before it where there are none after.
      if (!inner && to < line.length && kind(line[to], big) === 0 && was !== 0) run();
    }
    if (!inner && was !== 0 && (to >= line.length || kind(line[to - 1], big) !== 0)) while (from > 0 && kind(line[from - 1], big) === 0) from--;
    return span(from, to);
  }
  if (what === '"' || what === "'" || what === '`') {
    const marks: number[] = [];
    for (let n = 0; n < line.length; n++) if (line[n] === what && line[n - 1] !== '\\') marks.push(n);
    for (let n = 0; n + 1 < marks.length; n += 2) {
      const [open, close] = [marks[n]!, marks[n + 1]!];
      if (at.col <= close && (at.col >= open || n === 0)) return inner ? span(open + 1, close) : span(open, close + 1);
    }
    return null;
  }
  const pair = PAIRS[what];
  if (!pair) return null;
  let depth = 0;
  let open = -1;
  for (let n = at.col; n >= 0; n--) {
    if (line[n] === pair[1] && n !== at.col) depth++;
    else if (line[n] === pair[0]) {
      if (depth === 0) {
        open = n;
        break;
      }
      depth--;
    }
  }
  if (open === -1) return null;
  depth = 0;
  for (let n = open + 1; n < line.length; n++) {
    if (line[n] === pair[0]) depth++;
    else if (line[n] === pair[1]) {
      if (depth === 0) return inner ? span(open + 1, n) : span(open, n + 1);
      depth--;
    }
  }
  return null;
}

/** Where `pattern` is next found from `at` (after it, or before it), going round past the end; null where it is nowhere. */
export function searched(lines: readonly string[], at: Pos, pattern: string, forward: boolean): Pos | null {
  if (!pattern) return null;
  const count = lines.length;
  for (let n = 0; n <= count; n++) {
    const line = (at.line + (forward ? n : -n) + count * 2) % count;
    const text = lines[line]!;
    if (forward) {
      const from = n === 0 ? at.col + 1 : 0;
      const found = n === count ? text.slice(0, at.col + 1).indexOf(pattern) : text.indexOf(pattern, from);
      if (found !== -1 && (n !== count || found <= at.col)) return pos(line, found);
    } else {
      const upTo = n === 0 ? at.col - 1 : text.length;
      if (upTo < 0) continue;
      const found = text.lastIndexOf(pattern, upTo);
      if (found !== -1 && (n !== count || found >= at.col)) return pos(line, found);
    }
  }
  return null;
}

/** The text a span covers, its lines joined by newlines. */
export function textOf(lines: readonly string[], span: Span): string {
  if (span.linewise) return lines.slice(span.from.line, span.to.line + 1).join('\n');
  if (span.from.line === span.to.line) return lines[span.from.line]!.slice(span.from.col, span.to.col);
  return [lines[span.from.line]!.slice(span.from.col), ...lines.slice(span.from.line + 1, span.to.line), lines[span.to.line]!.slice(0, span.to.col)].join('\n');
}
