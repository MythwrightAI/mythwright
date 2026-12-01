// A box of plain text as Vim works on it (`vim.ts`'s `Buffer`): its lines
// are the lines of the text. The composer is one (`vimarea.ts`, over its
// box of text), and so is the text Vim's cases are played on
// (`vim.test.ts`, over `heldText`). What the text is kept in, and how a
// change to it is undone, is the store's.

import type { Buffer, Clip, Mode } from './vim.ts';
import { textOf } from './vimtext.ts';
import type { Pos, Span } from './vimtext.ts';

/** Where the text is kept: what it says and where the selection's two ends are, as places in it. */
export interface TextStore {
  read(): { text: string; anchor: number; head: number };
  /** A change to the text that undoing takes back, and where the cursor is after it. */
  write(text: string, at: number): void;
  select(anchor: number, head: number): void;
  /** What is written from here is undone apart from what was written before. */
  begin?(): void;
  undo(): void;
  redo(): void;
}

export class TextBuffer implements Buffer {
  readonly blocks = false;
  private store: TextStore;
  private options: { ownEnter?: boolean; half?: () => number; shown?: (mode: Mode) => void };
  constructor(store: TextStore, options: { ownEnter?: boolean; half?: () => number; shown?: (mode: Mode) => void } = {}) {
    this.store = store;
    this.options = options;
  }

  get ownEnter(): boolean {
    return this.options.ownEnter ?? false;
  }

  lines(): string[] {
    return this.store.read().text.split('\n');
  }

  private offset(at: Pos): number {
    const lines = this.lines();
    let offset = 0;
    for (let line = 0; line < at.line && line < lines.length; line++) offset += lines[line]!.length + 1;
    return offset + Math.min(at.col, lines[at.line]?.length ?? 0);
  }

  private posOf(offset: number): Pos {
    const lines = this.lines();
    let line = 0;
    while (line + 1 < lines.length && offset > lines[line]!.length) offset -= lines[line++]!.length + 1;
    return { line, col: Math.min(offset, lines[line]!.length) };
  }

  cursor(): Pos {
    return this.posOf(this.store.read().head);
  }

  chosen(): { from: Pos; to: Pos } | null {
    const { anchor, head } = this.store.read();
    return anchor === head ? null : { from: this.posOf(Math.min(anchor, head)), to: this.posOf(Math.max(anchor, head)) };
  }

  place(at: Pos): void {
    const offset = this.offset(at);
    this.store.select(offset, offset);
  }

  choose(anchor: Pos, head: Pos): void {
    this.store.select(this.offset(anchor), this.offset(head));
  }

  copy(span: Span): Clip {
    return { text: textOf(this.lines(), span), linewise: span.linewise };
  }

  remove(span: Span): void {
    const { text } = this.store.read();
    if (!span.linewise) {
      const from = this.offset(span.from);
      return this.store.write(text.slice(0, from) + text.slice(this.offset(span.to)), from);
    }
    const lines = this.lines();
    const kept = [...lines.slice(0, span.from.line), ...lines.slice(span.to.line + 1)];
    const next = kept.length > 0 ? kept : [''];
    const line = Math.min(span.from.line, next.length - 1);
    this.store.write(next.join('\n'), next.slice(0, line).reduce((all, one) => all + one.length + 1, 0));
  }

  private insert(at: number, put: string, cursor: number): void {
    const { text } = this.store.read();
    this.store.write(text.slice(0, at) + put + text.slice(at), cursor);
  }

  putText(clip: Clip, at: Pos): { from: Pos; to: Pos } {
    const offset = this.offset(at);
    this.insert(offset, clip.text, offset + clip.text.length);
    return { from: this.posOf(offset), to: this.posOf(offset + clip.text.length) };
  }

  putLines(clip: Clip, line: number, below: boolean): number {
    const lines = this.lines();
    const where = below ? this.offset({ line, col: lines[line]!.length }) : this.offset({ line, col: 0 });
    const put = below ? `\n${clip.text}` : `${clip.text}\n`;
    this.insert(where, put, where + (below ? 1 : 0));
    return below ? line + 1 : line;
  }

  type(typed: string): void {
    for (const letter of typed) {
      const { head } = this.store.read();
      if (letter !== '\b') this.insert(head, letter, head + 1);
      else if (head > 0) {
        const { text } = this.store.read();
        this.store.write(text.slice(0, head - 1) + text.slice(head), head - 1);
      }
    }
  }

  openLine(line: number, below: boolean): Pos {
    const lines = this.lines();
    const where = below ? this.offset({ line, col: lines[line]!.length }) : this.offset({ line, col: 0 });
    this.insert(where, '\n', below ? where + 1 : where);
    return below ? { line: line + 1, col: 0 } : { line, col: 0 };
  }

  begin(): void {
    this.store.begin?.();
  }

  undo(): void {
    this.store.undo();
  }

  redo(): void {
    this.store.redo();
  }

  half(): number {
    return this.options.half?.() ?? 5;
  }

  shown(mode: Mode): void {
    this.options.shown?.(mode);
  }
}

/** Text held in memory, each change undone whole: what Vim's cases are played on. */
export function heldText(text: string, at = 0): TextStore & { now(): { text: string; anchor: number; head: number } } {
  let now = { text, anchor: at, head: at };
  const undone: (typeof now)[] = [];
  const redone: (typeof now)[] = [];
  let fresh = true;
  return {
    read: () => now,
    now: () => now,
    write: (text, cursor) => {
      // Where a change undone is undone to: as it was before, the cursor at the start of what changed.
      if (fresh) {
        let head = 0;
        while (head < now.text.length && now.text[head] === text[head]) head++;
        undone.push({ ...now, anchor: head, head });
      }
      fresh = false;
      redone.length = 0;
      now = { text, anchor: cursor, head: cursor };
    },
    select: (anchor, head) => {
      now = { ...now, anchor, head };
    },
    begin: () => {
      fresh = true;
    },
    undo: () => {
      const was = undone.pop();
      if (!was) return;
      redone.push(now);
      now = was;
      fresh = true;
    },
    redo: () => {
      const was = redone.pop();
      if (!was) return;
      undone.push(now);
      now = was;
    },
  };
}
