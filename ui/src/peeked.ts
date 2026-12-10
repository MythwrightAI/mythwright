// A file attached, looked at before it goes or once it is posted (card 932; the owner, 2026-12-04: "a way for the
// user to quickly confirm what they're sending to the channel"), in `views/peek.tsx`: how it is shown, what of it is
// read, and what a name comes to where there is little room. Functions of plain values, with their cases
// (`peeked.test.ts`).
//
// Only as much is read as is shown (`TABLE_ROWS` rows of a table, `TEXT_MOST` of a text): the page stops reading the
// file there, and says how much more there is, exactly where it was read to its end and about as much as the rest of
// its size comes to where it was not.

import { records } from './csv.ts';
import { PICTURES } from './pasted.ts';

/** How a file is shown: as itself, as a table, as text, as the browser shows a PDF, or not at all. */
export type PeekKind = 'picture' | 'table' | 'text' | 'pdf' | 'none';

/** The rows of a table shown under its header. */
export const TABLE_ROWS = 500;
/** The most of a table that is read, whatever its rows: a line of it may be very long. */
export const TABLE_MOST = 4 * 1024 * 1024;
/** The most of a text that is read and shown. */
export const TEXT_MOST = 256 * 1024;

/** Endings of files that are text, as their name says: written, data, code. */
const TEXT_ENDINGS = new Set(
  'txt text md markdown rst adoc org log json jsonl ndjson yaml yml toml ini cfg conf xml svg html htm css scss less js mjs cjs jsx ts tsx mts py rb rs go java kt kts swift c h cc cpp hpp cs php lua r sql sh bash zsh fish ps1 bat pl ex exs erl hs ml scala clj dart vue svelte tex bib diff patch gitignore dockerfile makefile'.split(' '),
);
/** Types that are text though their kind is not `text/`. */
const TEXT_TYPES = new Set(['application/json', 'application/xml', 'application/javascript', 'application/x-yaml', 'application/toml', 'application/x-sh']);

/** The ending of a name, small: `csv`, or the whole name where it is one a file is known by (`Makefile`). */
function endingOf(name: string): string {
  const trimmed = name.trim().toLowerCase();
  const dot = trimmed.lastIndexOf('.');
  return dot >= 0 ? trimmed.slice(dot + 1) : trimmed;
}

/** How a file called `name`, of the type `media`, is shown. */
export function peekKind(name: string, media: string): PeekKind {
  const type = media.toLowerCase().split(';')[0]!.trim();
  const ending = endingOf(name);
  if (PICTURES.includes(type)) return 'picture';
  if (ending === 'csv' || ending === 'tsv' || type === 'text/csv' || type === 'text/tab-separated-values') return 'table';
  if (ending === 'pdf' || type === 'application/pdf') return 'pdf';
  if (type.startsWith('text/') || TEXT_TYPES.has(type) || TEXT_ENDINGS.has(ending)) return 'text';
  return 'none';
}

/** Whether a table is read with tabs between its cells. */
export const tabbed = (name: string, media: string) => endingOf(name) === 'tsv' || media.toLowerCase().startsWith('text/tab-separated-values');

/** What was read of a file: its text, how many of its bytes, and whether that was all of it. */
export interface Read {
  text: string;
  bytes: number;
  whole: boolean;
}

/**
 * A file of `size` bytes read as the browser hands it over, kept to `most` bytes however it is handed: in many small
 * pieces, or (on a busy machine, the page slow to take them) the whole file in one. Kept to whole pieces, a file
 * handed over in one was drawn to its last line, past the most, and said nothing of being read in part (card 1249).
 */
export class Reading {
  readonly size: number;
  readonly most: number;
  private decoder = new TextDecoder();
  private text = '';
  private bytes = 0;
  private whole = false;

  constructor(size: number, most: number) {
    this.size = size;
    this.most = most;
  }

  /** Takes in a piece of the file, as far as `most` reaches; whether nothing more is to be read. */
  heard(piece: Uint8Array): boolean {
    const kept = piece.subarray(0, Math.max(0, this.most - this.bytes));
    this.bytes += kept.byteLength;
    // A letter cut in two where `most` falls is held back, and left out where the file is not read to its end.
    this.text += this.decoder.decode(kept, { stream: true });
    // All of it read, it is whole, whether or not the end was yet said.
    if (this.bytes >= this.size) this.ended();
    return this.whole || this.bytes >= this.most;
  }

  /** The end of the file, said. */
  ended() {
    if (this.whole) return;
    this.whole = true;
    this.text += this.decoder.decode();
  }

  /** What is read so far. */
  read(): Read {
    return { text: this.text, bytes: this.bytes, whole: this.whole };
  }
}

/** Whether enough of a table has been read to show its rows: a few lines past them, a cell may hold a line's end. */
export function enoughOfTable(text: string): boolean {
  let lines = 0;
  for (let at = text.indexOf('\n'); at >= 0; at = text.indexOf('\n', at + 1)) if ((lines += 1) > TABLE_ROWS + 8) return true;
  return false;
}

/** A table as it is shown: its header, its first rows, how many more there are, and whether that is reckoned from its size. */
export interface Shown {
  head: string[];
  rows: string[][];
  more: number;
  about: boolean;
}

/** The lines of a TSV file, each as its cells. A line with nothing on it is left out. */
function tabRecords(text: string): string[][] {
  return text
    .replace(/^﻿/, '')
    .split(/\r?\n/)
    .filter((line) => line !== '')
    .map((line) => line.split('\t'));
}

/** What a table of `size` bytes shows of what was read of it: where it was not read to its end, its last line may be cut, and is not shown. */
export function tableOf(read: Read, size: number, tabs: boolean): Shown {
  const all = tabs ? tabRecords(read.text) : records(read.text).map((one) => one.cells);
  const lines = read.whole ? all : all.slice(0, -1);
  const [head = [], ...body] = lines;
  const rows = body.slice(0, TABLE_ROWS);
  const past = Math.max(0, body.length - TABLE_ROWS);
  if (read.whole || lines.length === 0) return { head, rows, more: past, about: false };
  // What is not read is reckoned at the length of a line of what was.
  const unread = Math.max(0, size - read.bytes);
  return { head, rows, more: past + Math.round(unread / (read.bytes / lines.length)), about: unread > 0 };
}

/** What is said under a table of what is not shown of it. */
export function moreSaid(shown: Shown): string | null {
  if (shown.more === 0) return null;
  const rows = shown.more.toLocaleString('en');
  return shown.about ? `And about ${rows} more ${shown.more === 1 ? 'row' : 'rows'}, not read here.` : `And ${rows} more ${shown.more === 1 ? 'row' : 'rows'}.`;
}

/** The lines of a text as they are shown; where it was not read to its end, the last is cut, and is not shown. */
export function linesOf(read: Read): string[] {
  const lines = read.text.replace(/^﻿/, '').split(/\r?\n/);
  if (!read.whole) lines.pop();
  else if (lines.at(-1) === '') lines.pop();
  return lines;
}

/** A name cut where there is little room, its ending kept whole (`quarterly-report…2026.csv`): its start, which gives way, and its end. */
export function endKept(name: string): [string, string] {
  const dot = name.lastIndexOf('.');
  const ending = dot > 0 && name.length - dot <= 8 ? name.length - dot : 0;
  const kept = Math.min(name.length, ending + 4);
  // Short enough to need no cut, it is all start: it gives way only where even it does not fit.
  if (name.length <= kept + 3) return [name, ''];
  return [name.slice(0, name.length - kept), name.slice(name.length - kept)];
}
