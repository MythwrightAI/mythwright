// Vim mode: the machine of modes and keys, over a box written in that it
// sees as lines (`Buffer`). Normal, Insert, Visual and Visual Line; counts,
// motions (`vimtext.ts`), operators with motions and text objects, `.`,
// registers, `/` and `?` with `n` and `N`. It is told each key as Vim names
// it (`vimKeyOf`) and says whether it took it: a key it does not take is
// left to whatever else hears it (the keymap's own keys, the box's), which
// is how Escape in Normal mode still closes what is over the page and
// Ctrl and B in Visual mode bolds the words Visual chose. What a box is to
// it is the box's (`write/vimmed.ts` for a page's editor, `vimarea.ts` for
// the composer); what hears keys is `vimkeys.ts`. Its cases are
// `vim.test.ts`, played on plain text (`vimbuffer.ts`).

import { before, clamped, firstWritten, FINDING, AFTER_G, MOTION_KEYS, moved, OBJECTS, objectOf, same, searched, spanned, wordEnd } from './vimtext.ts';
import type { Found, Motion, Pos, Span } from './vimtext.ts';
import type { Pressed } from './commands.ts';

export type Mode = 'normal' | 'insert' | 'visual' | 'visual_line';

/** What a register holds: the text, whether it is whole lines, and what the box it came from keeps beside it (a page's marks). */
export interface Clip {
  text: string;
  linewise: boolean;
  rich?: unknown;
}

/** A box written in, as Vim works on it. */
export interface Buffer {
  /** Its text, a line to each block or line. */
  lines(): string[];
  /** Where the cursor is, as a caret is: before the letter it is on. */
  cursor(): Pos;
  /** What is chosen, as carets at its two ends in order; null where nothing is. */
  chosen(): { from: Pos; to: Pos } | null;
  place(at: Pos): void;
  /** Chooses from `anchor` to `head`, as carets, `head` where the cursor is. */
  choose(anchor: Pos, head: Pos): void;
  copy(span: Span): Clip;
  remove(span: Span): void;
  /** Puts what is held at `at`; where it went. */
  putText(clip: Clip, at: Pos): { from: Pos; to: Pos };
  /** Puts what is held as whole lines below or above `line`; the first line it is now. */
  putLines(clip: Clip, line: number, below: boolean): number;
  /** Types at the cursor as Insert mode would: `\n` a new line, `\b` takes a letter back. */
  type(text: string): void;
  /** A new empty line below or above `line`, the cursor on it; where it is. */
  openLine(line: number, below: boolean): Pos;
  /** A change begins: what is written from here is undone apart from what was written before. */
  begin(): void;
  undo(): void;
  redo(): void;
  /** How many lines half a screen is. */
  half(): number;
  /** Whether each line is a block of a page, which `{` and `}` go by. */
  readonly blocks: boolean;
  /** Whether Enter in Normal mode is the box's own (the composer sends with it). */
  readonly ownEnter?: boolean;
  /** Draws the mode it is in. */
  shown(mode: Mode): void;
}

/** The registers: `"` whatever was last deleted or yanked, `0` what was last yanked, `a` to `z` named, `_` nothing. */
export interface Registers {
  get(name: string): Clip | undefined;
  set(name: string, clip: Clip, yanked: boolean): void;
}

export function registers(): Registers {
  const held = new Map<string, Clip>();
  return {
    get: (name) => held.get(name.toLowerCase()),
    set: (name, clip, yanked) => {
      if (name === '_') return;
      held.set('"', clip);
      if (yanked) held.set('0', clip);
      if (/^[a-z]$/i.test(name)) held.set(name.toLowerCase(), clip);
    },
  };
}

/** Vim's state in one box. */
export interface Vim {
  mode: Mode;
  /** Keys of a command not yet whole, in Normal or Visual mode. */
  keys: string[];
  /** Visual mode's ends: where it began, and where the cursor is; on letters. */
  anchor: Pos;
  head: Pos;
  /** What Visual mode last chose, to know when something else chose otherwise. */
  set: { from: Pos; to: Pos } | null;
  /** The column `j` and `k` keep to. */
  want: number;
  /** A search being typed after `/` or `?`. */
  searching: { forward: boolean; typed: string } | null;
  search: { pattern: string; forward: boolean } | null;
  found: Found | null;
  /** The keys of the last change, which `.` plays again, and those of one going on in Insert mode. */
  last: string[] | null;
  recording: string[] | null;
  replaying: boolean;
}

export function vimState(): Vim {
  const start = { line: 0, col: 0 };
  return { mode: 'normal', keys: [], anchor: start, head: start, set: null, want: 0, searching: null, search: null, found: null, last: null, recording: null, replaying: false };
}

/** The keys Vim takes beside those that write a letter. */
const NAMED_KEYS = new Set(['escape', 'ctrl+[', 'enter', 'backspace', 'delete', 'tab', 'left', 'right', 'up', 'down', 'ctrl+d', 'ctrl+u', 'ctrl+r']);
const BY_NAME: Record<string, string> = { Escape: 'escape', Enter: 'enter', Backspace: 'backspace', Delete: 'delete', Tab: 'tab', ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down' };

/** A key press as Vim names it: what it types (`G`, `$`, `:`), a key by its name, or Ctrl and a letter; null where Vim has no use for it. */
export function vimKeyOf(event: Pressed): string | null {
  if (event.metaKey || event.altKey) return null;
  if (event.ctrlKey) {
    const letter = event.key.length === 1 ? event.key.toLowerCase() : '';
    const key = `ctrl+${letter}`;
    return !event.shiftKey && NAMED_KEYS.has(key) ? key : null;
  }
  // Held with Shift, a named key is the box's: Shift and an arrow chooses, Shift and Enter breaks a line.
  if (BY_NAME[event.key]) return event.shiftKey ? null : BY_NAME[event.key]!;
  return [...event.key].length === 1 ? event.key : null;
}

/** A command as its keys came to. */
export interface Command {
  register: string;
  /** The count given, or 0 where none was. */
  count: number;
  operator?: string;
  motion?: Motion;
  object?: { inner: boolean; what: string };
  /** An operator given twice (`dd`): on whole lines. */
  lines?: boolean;
  action?: string;
  char?: string;
}

const OPERATORS = new Set(['d', 'c', 'y']);
const NORMAL_ACTIONS = new Set(['x', 'X', 's', 'S', 'D', 'C', 'Y', 'p', 'P', 'u', 'ctrl+r', '.', 'i', 'a', 'I', 'A', 'o', 'O', 'v', 'V', 'n', 'N', '/', '?', 'J', '~', 'r', 'delete']);
const VISUAL_ACTIONS = new Set(['d', 'x', 'X', 'D', 'c', 's', 'C', 'S', 'y', 'Y', 'p', 'P', 'o', 'v', 'V', 'J', '~', 'r', 'n', 'N', '/', '?', 'delete']);
/** The changes `.` plays again. */
const CHANGES = new Set(['x', 'X', 's', 'S', 'D', 'C', 'p', 'P', 'J', '~', 'r', 'i', 'a', 'I', 'A', 'o', 'O', 'delete']);

/** What keys come to: a command, `more` where they go on, null where they are none. */
export function parsed(keys: readonly string[], visual: boolean): Command | 'more' | null {
  let at = 0;
  let register = '"';
  if (keys[0] === '"') {
    if (keys.length < 2) return 'more';
    if (!/^[a-z0-9"_]$/i.test(keys[1]!)) return null;
    register = keys[1]!;
    at = 2;
  }
  const counted = () => {
    let written = '';
    while (at < keys.length && /^[0-9]$/.test(keys[at]!) && !(written === '' && keys[at] === '0')) written += keys[at++];
    return written ? Number(written) : 0;
  };
  const motionOf = (key: string): Motion | 'more' | null => {
    if (MOTION_KEYS.has(key)) return { key };
    if (key === 'g') {
      if (at >= keys.length) return 'more';
      const next = keys[at++]!;
      return AFTER_G.has(next) ? { key: next === 'g' ? 'gg' : `g${next}` } : null;
    }
    if (FINDING.has(key)) {
      if (at >= keys.length) return 'more';
      return { key, char: keys[at++] };
    }
    return null;
  };
  const objectAt = (): Command['object'] | 'more' | null => {
    if (at >= keys.length) return 'more';
    const what = keys[at++]!;
    return OBJECTS.has(what) ? { inner: keys[at - 2] === 'i', what } : null;
  };
  const first = counted();
  if (at >= keys.length) return 'more';
  const key = keys[at++]!;
  if (!visual && OPERATORS.has(key)) {
    const second = counted();
    const count = first || second ? (first || 1) * (second || 1) : 0;
    if (at >= keys.length) return 'more';
    const next = keys[at++]!;
    if (next === key) return { register, count, operator: key, lines: true };
    if (next === 'i' || next === 'a') {
      const object = objectAt();
      return object === 'more' || object === null ? object : { register, count, operator: key, object };
    }
    const motion = motionOf(next);
    return motion === 'more' || motion === null ? motion : { register, count, operator: key, motion };
  }
  if (visual && (key === 'i' || key === 'a')) {
    const object = objectAt();
    return object === 'more' || object === null ? object : { register, count: first, object };
  }
  if ((visual ? VISUAL_ACTIONS : NORMAL_ACTIONS).has(key)) {
    if (key === 'r') {
      if (at >= keys.length) return 'more';
      return { register, count: first, action: 'r', char: keys[at] };
    }
    return { register, count: first, action: key };
  }
  const motion = motionOf(key);
  return motion === 'more' || motion === null ? motion : { register, count: first, motion };
}

/** The letter before a caret, as a position on a letter (the end of what is chosen, back to its last letter). */
const back = (at: Pos): Pos => (at.col > 0 ? { line: at.line, col: at.col - 1 } : at);
const next = (at: Pos): Pos => ({ line: at.line, col: at.col + 1 });

/** What Visual mode covers, from its two ends. */
function visualSpan(lines: readonly string[], vim: Vim): Span {
  const [a, b] = before(vim.head, vim.anchor) ? [vim.head, vim.anchor] : [vim.anchor, vim.head];
  if (vim.mode === 'visual_line') return { from: { line: a.line, col: 0 }, to: { line: b.line, col: lines[b.line]?.length ?? 0 }, linewise: true };
  return { from: a, to: { line: b.line, col: Math.min(b.col + 1, lines[b.line]?.length ?? 0) }, linewise: false };
}

/** The motions that keep to the column the cursor had before going over shorter lines. */
const KEEPS_COLUMN = new Set(['j', 'k', 'up', 'down', 'ctrl+d', 'ctrl+u']);

/** The column `j` and `k` keep to: the one kept, where the cursor is still where it took it; else where the cursor is. */
function kept(lines: readonly string[], at: Pos, want: number): number {
  const length = lines[at.line]?.length ?? 0;
  return Math.max(0, Math.min(want, length - 1)) === at.col ? want : at.col;
}

/** Chooses what Visual mode covers, the cursor at its head. */
function showVisual(buffer: Buffer, vim: Vim): void {
  const lines = buffer.lines();
  const span = visualSpan(lines, vim);
  if (before(vim.head, vim.anchor)) buffer.choose(span.to, span.from);
  else buffer.choose(span.from, span.to);
  vim.set = same(span.from, span.to) ? null : { from: span.from, to: span.to };
}

/** Goes into a mode, and has the box draw it. */
function into(buffer: Buffer, vim: Vim, mode: Mode): void {
  vim.mode = mode;
  vim.keys = [];
  if (mode !== 'visual' && mode !== 'visual_line') vim.set = null;
  buffer.shown(mode);
}

/** Back to Normal mode with the cursor on a letter at `at`. */
function toNormal(buffer: Buffer, vim: Vim, at: Pos): void {
  into(buffer, vim, 'normal');
  const lines = buffer.lines();
  const on = clamped(lines, at);
  buffer.place(on);
  vim.want = on.col;
}

/** Where something chosen by other means than Vim (a pointer, a find) is taken up: Visual mode where words are chosen, Normal where they are not. */
function synced(buffer: Buffer, vim: Vim): void {
  if (vim.mode === 'insert') return;
  const chosen = buffer.chosen();
  const visual = vim.mode === 'visual' || vim.mode === 'visual_line';
  const was = vim.set;
  const differs = chosen === null ? was !== null : was === null || !same(was.from, chosen.from) || !same(was.to, chosen.to);
  if (!differs || (!visual && chosen === null)) return;
  if (chosen === null) return toNormal(buffer, vim, vim.head);
  into(buffer, vim, 'visual');
  vim.anchor = chosen.from;
  vim.head = back(chosen.to);
  vim.set = chosen;
}

/** What Vim says of itself on the status line. */
export function said(vim: Vim): { mode: string; keys: string } {
  const mode = { normal: 'NORMAL', insert: 'INSERT', visual: 'VISUAL', visual_line: 'VISUAL LINE' }[vim.mode];
  if (vim.searching) return { mode, keys: `${vim.searching.forward ? '/' : '?'}${vim.searching.typed}` };
  return { mode, keys: vim.keys.map((one) => (one.length > 1 ? `<${one}>` : one)).join('') };
}

/** Whether Vim waits for more of a command or a search: then the keymap's Vim contexts are not heard, and every key is Vim's. */
export const pending = (vim: Vim): boolean => vim.keys.length > 0 || vim.searching !== null;

/**
 * Tells Vim a key (`vimKeyOf`) pressed in `buffer`; whether it took it. A key it does not take is left to the box
 * and to the keymap: in Insert mode all but Escape, and in Normal mode Escape with nothing waiting and the keys
 * held with Ctrl that are not Vim's.
 */
export function press(vim: Vim, key: string, buffer: Buffer, held: Registers): boolean {
  synced(buffer, vim);
  if (vim.searching) return searchKey(vim, key, buffer);
  if (vim.mode === 'insert') return insertKey(vim, key, buffer);
  const writes = [...key].length === 1;
  if (!writes && !NAMED_KEYS.has(key)) return false;
  if (key === 'escape' || key === 'ctrl+[') {
    if (vim.keys.length > 0) {
      vim.keys = [];
      buffer.shown(vim.mode);
      return true;
    }
    if (vim.mode === 'normal') return false;
    toNormal(buffer, vim, vim.head);
    return true;
  }
  if (key === 'enter' && buffer.ownEnter && vim.keys.length === 0) return false;
  vim.keys.push(key);
  const visual = vim.mode !== 'normal';
  const command = parsed(vim.keys, visual);
  if (command === 'more') {
    buffer.shown(vim.mode);
    return true;
  }
  const keys = vim.keys;
  vim.keys = [];
  if (command) {
    buffer.begin();
    if (visual) inVisual(vim, command, buffer, held);
    else inNormal(vim, command, keys, buffer, held);
  }
  buffer.shown(vim.mode);
  return true;
}

function insertKey(vim: Vim, key: string, buffer: Buffer): boolean {
  if (key === 'escape' || key === 'ctrl+[') {
    if (vim.recording) vim.last = [...vim.recording, 'escape'];
    vim.recording = null;
    const at = buffer.cursor();
    toNormal(buffer, vim, { line: at.line, col: Math.max(0, at.col - 1) });
    return true;
  }
  const typed = [...key].length === 1 ? key : key === 'enter' ? '\n' : key === 'backspace' ? '\b' : null;
  if (vim.replaying) {
    if (typed !== null) buffer.type(typed);
    return true;
  }
  // Typed into a change, it is part of what `.` plays again; anything else (an arrow) ends what is kept of it.
  if (vim.recording) {
    if (typed !== null) vim.recording.push(key);
    else vim.recording = null;
  }
  return false;
}

function searchKey(vim: Vim, key: string, buffer: Buffer): boolean {
  const searching = vim.searching!;
  if (key === 'escape' || key === 'ctrl+[' || (key === 'backspace' && searching.typed === '')) vim.searching = null;
  else if (key === 'backspace') searching.typed = searching.typed.slice(0, -1);
  else if (key === 'enter') {
    vim.searching = null;
    const pattern = searching.typed || vim.search?.pattern || '';
    if (pattern) {
      vim.search = { pattern, forward: searching.forward };
      goTo(vim, buffer, searched(buffer.lines(), whereNow(vim, buffer), pattern, searching.forward));
    }
  } else if ([...key].length === 1) searching.typed += key;
  buffer.shown(vim.mode);
  return true;
}

/** Where the cursor is to Vim: Visual mode's head, or the letter it is on. */
function whereNow(vim: Vim, buffer: Buffer): Pos {
  return vim.mode === 'normal' ? clamped(buffer.lines(), buffer.cursor()) : vim.head;
}

/** Moves the cursor (Normal) or Visual mode's head to `to`. */
function goTo(vim: Vim, buffer: Buffer, to: Pos | null, want?: number): void {
  if (!to) return;
  const lines = buffer.lines();
  const on = clamped(lines, to);
  vim.want = want ?? on.col;
  if (vim.mode === 'normal') return buffer.place(on);
  vim.head = on;
  showVisual(buffer, vim);
}

/** Yanks, deletes or changes `span`. */
function operate(vim: Vim, operator: string, span: Span, command: Command, buffer: Buffer, held: Registers, cursor: Pos): void {
  const clip = buffer.copy(span);
  if (operator === 'y') {
    held.set(command.register, clip, true);
    return toNormal(buffer, vim, span.linewise ? (vim.mode === 'normal' ? cursor : span.from) : before(cursor, span.from) ? cursor : span.from);
  }
  held.set(command.register, clip, false);
  if (operator === 'c') {
    // Lines changed keep one line, empty, to write in.
    buffer.remove(span.linewise ? { ...span, linewise: false } : span);
    into(buffer, vim, 'insert');
    buffer.place(span.from);
    return;
  }
  buffer.remove(span);
  const lines = buffer.lines();
  if (span.linewise) {
    const line = Math.min(span.from.line, lines.length - 1);
    return toNormal(buffer, vim, { line, col: firstWritten(lines[line] ?? '') });
  }
  toNormal(buffer, vim, span.from);
}

/** Puts a register's text after or before the cursor (or a line), `count` times. */
function put(vim: Vim, clip: Clip, after: boolean, at: Pos, count: number, buffer: Buffer): void {
  const lines = buffer.lines();
  if (clip.linewise) {
    let first = at.line;
    for (let n = 0; n < count; n++) first = buffer.putLines(clip, at.line, after);
    const now = buffer.lines();
    return toNormal(buffer, vim, { line: first, col: firstWritten(now[first] ?? '') });
  }
  let where = after && (lines[at.line]?.length ?? 0) > 0 ? next(at) : at;
  let to = where;
  for (let n = 0; n < count; n++) {
    to = buffer.putText(clip, where).to;
    where = to;
  }
  toNormal(buffer, vim, { line: to.line, col: Math.max(0, to.col - 1) });
}

/** Joins `count` lines from `line` (at least two), a space between where both have words. */
function join(vim: Vim, line: number, count: number, buffer: Buffer): void {
  let at: Pos = { line, col: 0 };
  for (let n = 1; n < Math.max(2, count); n++) {
    const lines = buffer.lines();
    if (line + 1 >= lines.length) break;
    const here = lines[line]!;
    const there = lines[line + 1]!;
    const lead = there.length - there.trimStart().length;
    buffer.remove({ from: { line, col: here.length }, to: { line: line + 1, col: lead }, linewise: false });
    at = { line, col: here.length };
    if (here.length > 0 && there.trim() !== '' && !/\s$/.test(here)) {
      buffer.place(at);
      buffer.type(' ');
    }
  }
  toNormal(buffer, vim, at);
}

/** Every letter of `text` in the other case. */
const swapped = (text: string) => [...text].map((one) => (one === one.toUpperCase() ? one.toLowerCase() : one.toUpperCase())).join('');

/** Replaces the letters of a line from `from` to `to` with `text`, as typed. */
function retype(buffer: Buffer, line: number, from: number, to: number, text: string): void {
  buffer.remove({ from: { line, col: from }, to: { line, col: to }, linewise: false });
  buffer.place({ line, col: from });
  buffer.type(text);
}

function inNormal(vim: Vim, command: Command, keys: string[], buffer: Buffer, held: Registers): void {
  const lines = buffer.lines();
  const at = clamped(lines, buffer.cursor());
  const count = command.count || 1;
  const line = lines[at.line] ?? '';
  vim.want = kept(lines, at, vim.want);
  const context = { lines, want: vim.want, blocks: buffer.blocks, found: vim.found, half: buffer.half() };
  const motionTo = (motion: Motion) => moved(context, at, motion, motion.key === 'G' || motion.key === 'gg' ? command.count : count);
  if (command.action && CHANGES.has(command.action)) vim.last = keys;
  if (command.operator && command.operator !== 'y') vim.last = keys;
  if (command.operator) {
    let span: Span | null = null;
    if (command.lines) span = { from: { line: at.line, col: 0 }, to: { line: Math.min(lines.length - 1, at.line + count - 1), col: 0 }, linewise: true };
    else if (command.object) span = objectOf(lines, at, command.object.inner, command.object.what, count);
    else if (command.motion) {
      // `cw` on a word is `ce`: what follows the word stays.
      const word = command.operator === 'c' && (command.motion.key === 'w' || command.motion.key === 'W') && /\S/.test(line[at.col] ?? ' ');
      if (word) {
        let end = wordEnd(lines, at, command.motion.key === 'W');
        if (count > 1) end = moved(context, end, { key: command.motion.key === 'W' ? 'E' : 'e' }, count - 1)?.to ?? end;
        span = spanned(lines, at, end, 'inclusive');
      } else {
        const went = motionTo(command.motion);
        if (went) {
          span = spanned(lines, at, went.to, went.reach);
          if (went.found) vim.found = went.found;
        }
      }
    }
    if (span?.linewise) span = { ...span, to: { line: span.to.line, col: lines[span.to.line]?.length ?? 0 } };
    if (!span) return;
    operate(vim, command.operator, span, command, buffer, held, at);
    if (vim.mode === 'insert') vim.recording = [...keys];
    return;
  }
  if (command.motion) {
    const went = motionTo(command.motion);
    if (went?.found) vim.found = went.found;
    return goTo(vim, buffer, went?.to ?? null, went?.want ?? (KEEPS_COLUMN.has(command.motion.key) ? vim.want : undefined));
  }
  const end = { line: at.line, col: line.length };
  const insertAt = (where: Pos) => {
    into(buffer, vim, 'insert');
    buffer.place(where);
    vim.recording = [...keys];
  };
  switch (command.action) {
    case 'x':
    case 'delete':
      if (line.length > 0) operate(vim, 'd', { from: at, to: { line: at.line, col: Math.min(line.length, at.col + count) }, linewise: false }, command, buffer, held, at);
      return;
    case 'X':
      if (at.col > 0) operate(vim, 'd', { from: { line: at.line, col: Math.max(0, at.col - count) }, to: at, linewise: false }, command, buffer, held, at);
      return;
    case 's':
      operate(vim, 'c', { from: at, to: { line: at.line, col: Math.min(line.length, at.col + count) }, linewise: false }, command, buffer, held, at);
      vim.recording = [...keys];
      return;
    case 'S':
    case 'C':
    case 'D': {
      const last = Math.min(lines.length - 1, at.line + count - 1);
      const whole = command.action === 'S';
      const span = { from: whole ? { line: at.line, col: 0 } : at, to: { line: last, col: lines[last]!.length }, linewise: false };
      operate(vim, command.action === 'D' ? 'd' : 'c', span, command, buffer, held, at);
      if (command.action !== 'D') vim.recording = [...keys];
      return;
    }
    case 'Y':
      operate(vim, 'y', { from: { line: at.line, col: 0 }, to: { line: Math.min(lines.length - 1, at.line + count - 1), col: lines[Math.min(lines.length - 1, at.line + count - 1)]!.length }, linewise: true }, command, buffer, held, at);
      return;
    case 'p':
    case 'P': {
      const clip = held.get(command.register);
      if (clip) put(vim, clip, command.action === 'p', at, count, buffer);
      return;
    }
    case 'u':
      for (let n = 0; n < count; n++) buffer.undo();
      return toNormal(buffer, vim, buffer.cursor());
    case 'ctrl+r':
      for (let n = 0; n < count; n++) buffer.redo();
      return toNormal(buffer, vim, buffer.cursor());
    case '.':
      return again(vim, command.count, buffer, held);
    case 'i':
      return insertAt(at);
    case 'a':
      return insertAt(line.length > 0 ? next(at) : at);
    case 'I':
      return insertAt({ line: at.line, col: line.search(/\S/) === -1 ? line.length : line.search(/\S/) });
    case 'A':
      return insertAt(end);
    case 'o':
    case 'O': {
      into(buffer, vim, 'insert');
      buffer.openLine(at.line, command.action === 'o');
      vim.recording = [...keys];
      return;
    }
    case 'v':
    case 'V':
      into(buffer, vim, command.action === 'v' ? 'visual' : 'visual_line');
      vim.anchor = at;
      vim.head = at;
      return showVisual(buffer, vim);
    case 'n':
    case 'N':
      return findAgain(vim, buffer, command.action === 'N', count);
    case '/':
    case '?':
      vim.searching = { forward: command.action === '/', typed: '' };
      return;
    case 'J':
      return join(vim, at.line, command.count, buffer);
    case '~': {
      const to = Math.min(line.length, at.col + count);
      if (line.length === 0) return;
      retype(buffer, at.line, at.col, to, swapped(line.slice(at.col, to)));
      return toNormal(buffer, vim, { line: at.line, col: Math.min(to, line.length - 1) });
    }
    case 'r': {
      if (at.col + count > line.length || !command.char || [...command.char].length !== 1) return;
      retype(buffer, at.line, at.col, at.col + count, command.char.repeat(count));
      return toNormal(buffer, vim, { line: at.line, col: at.col + count - 1 });
    }
  }
}

function findAgain(vim: Vim, buffer: Buffer, reverse: boolean, count: number): void {
  if (!vim.search) return;
  let at: Pos | null = whereNow(vim, buffer);
  for (let n = 0; n < count && at; n++) at = searched(buffer.lines(), at, vim.search.pattern, vim.search.forward !== reverse);
  goTo(vim, buffer, at);
}

/** `.`: the last change played again, with the count given in place of its own. */
function again(vim: Vim, count: number, buffer: Buffer, held: Registers): void {
  if (!vim.last) return;
  let keys = [...vim.last];
  if (count) {
    const register = keys[0] === '"' ? keys.splice(0, 2) : [];
    while (keys.length > 0 && /^[1-9]$/.test(keys[0]!)) keys.shift();
    keys = [...register, ...String(count).split(''), ...keys];
  }
  vim.replaying = true;
  try {
    for (const key of keys) press(vim, key, buffer, held);
  } finally {
    vim.replaying = false;
  }
  vim.last = keys;
}

function inVisual(vim: Vim, command: Command, buffer: Buffer, held: Registers): void {
  const lines = buffer.lines();
  const count = command.count || 1;
  const span = visualSpan(lines, vim);
  if (command.object) {
    const covered = objectOf(lines, vim.head, command.object.inner, command.object.what, count);
    if (!covered) return;
    vim.anchor = covered.from;
    vim.head = back(covered.to);
    return showVisual(buffer, vim);
  }
  if (command.motion) {
    vim.want = kept(lines, vim.head, vim.want);
    const context = { lines, want: vim.want, blocks: buffer.blocks, found: vim.found, half: buffer.half() };
    const went = moved(context, vim.head, command.motion, command.motion.key === 'G' || command.motion.key === 'gg' ? command.count : count);
    if (went?.found) vim.found = went.found;
    return goTo(vim, buffer, went?.to ?? null, went?.want ?? (KEEPS_COLUMN.has(command.motion.key) ? vim.want : undefined));
  }
  const whole = { from: { line: span.from.line, col: 0 }, to: { line: span.to.line, col: lines[span.to.line]!.length }, linewise: true };
  switch (command.action) {
    case 'd':
    case 'x':
    case 'delete':
      return operate(vim, 'd', span, command, buffer, held, span.from);
    case 'D':
    case 'X':
      return operate(vim, 'd', whole, command, buffer, held, span.from);
    case 'c':
    case 's':
      return operate(vim, 'c', span, command, buffer, held, span.from);
    case 'C':
    case 'S':
      return operate(vim, 'c', whole, command, buffer, held, span.from);
    case 'y':
      return operate(vim, 'y', span, command, buffer, held, span.from);
    case 'Y':
      return operate(vim, 'y', whole, command, buffer, held, span.from);
    case 'p':
    case 'P': {
      // What was chosen goes, what is held comes in its place, and what was chosen is held after.
      const clip = held.get(command.register);
      if (!clip) return;
      const was = buffer.copy(span);
      buffer.remove(span);
      if (span.linewise) {
        const now = buffer.lines();
        const below = span.from.line > now.length - 1;
        put(vim, clip.linewise ? clip : { text: clip.text, linewise: true }, below, { line: Math.min(span.from.line, now.length - 1), col: 0 }, count, buffer);
      } else put(vim, clip.linewise ? { text: clip.text, linewise: false } : clip, false, span.from, count, buffer);
      held.set(command.register, was, false);
      return;
    }
    case 'o': {
      [vim.anchor, vim.head] = [vim.head, vim.anchor];
      return showVisual(buffer, vim);
    }
    case 'v':
    case 'V': {
      const mode = command.action === 'v' ? 'visual' : 'visual_line';
      if (vim.mode === mode) return toNormal(buffer, vim, vim.head);
      vim.mode = mode;
      return showVisual(buffer, vim);
    }
    case 'J':
      return join(vim, span.from.line, span.to.line - span.from.line + 1, buffer);
    case '~':
    case 'r': {
      for (let line = span.from.line; line <= span.to.line; line++) {
        const text = lines[line]!;
        const from = line === span.from.line && !span.linewise ? span.from.col : 0;
        const to = line === span.to.line && !span.linewise ? span.to.col : text.length;
        if (to <= from) continue;
        const part = text.slice(from, to);
        retype(buffer, line, from, to, command.action === '~' ? swapped(part) : (command.char ?? '').repeat([...part].length));
      }
      return toNormal(buffer, vim, span.from);
    }
    case 'n':
    case 'N':
      return findAgain(vim, buffer, command.action === 'N', count);
    case '/':
    case '?':
      vim.searching = { forward: command.action === '/', typed: '' };
      return;
  }
}
