// A file a table's cell names, opened from that cell: one of a project's
// folder as that project's file, any other of this machine in a tab of its
// own (`views/machinefile.tsx`), read a window at a time from the daemon
// (`/api/machine/file`) and followed as it grows (`/api/machine/follow`),
// from the folders the factory was told whose files are read. Asked here
// and not in `api.ts`, which is at its ceiling.

import { call, shown } from './api.ts';
import type { Tab } from './tab.ts';

/** A part of a file as the daemon sends it: where it begins and ends, of how much there is, and its words. */
export interface Window {
  size: number;
  from: number;
  upto: number;
  /** Nothing where the file is no text. */
  text?: string;
  binary: boolean;
}

/** A folder whose files are read, and who reads them: a scope, or `group:<id>`. */
export interface Folder {
  folder: string;
  reader: string;
}

const part = encodeURIComponent;

/** Its last part (`tail` bytes, before `upto` where it is said), or from `from` to its end. */
export function readFile(path: string, asked: { from?: number; upto?: number; tail?: number } = {}): Promise<Window> {
  const more = Object.entries(asked)
    .filter(([, value]) => value !== undefined)
    .map(([name, value]) => `&${name}=${value}`)
    .join('');
  return call('GET', `/machine/file?path=${part(path)}${more}`);
}

/** Where the browser hears of its size as it changes: an address it follows by itself, so it says which page asks. */
export const followed = (path: string) => shown(`/api/machine/follow?path=${part(path)}`);

export const folders = () => call<{ folders: Folder[] }>('GET', '/machine/folders');
export const allowFolder = (folder: string, reader: string) => call<{ folders: Folder[] }>('PUT', '/machine/folders', { folder, reader: reader.trim() || null });
export const forgetFolder = (folder: string) => call<{ folders: Folder[] }>('DELETE', `/machine/folders?folder=${part(folder)}`);

/** Whether a field's words name a file: as somebody chose, else as its table declared; of words only. */
export function opensFile(field: { kind: string; file?: boolean; file_chosen?: boolean | null }): boolean {
  return field.kind === 'text' && (field.file_chosen ?? field.file ?? false);
}

/**
 * What a cell's words open: a path in a project's folder is that project's file; one said from the top is a file of
 * this machine; one said from where it is is a file of the table's own project. Nothing for words that name nothing.
 */
export function opened(words: string, project: string | undefined, projects: readonly { id: string; path: string }[]): Tab | null {
  const path = words.trim();
  if (!path || path.includes('\n')) return null;
  const whole = path.startsWith('/') || /^[A-Za-z]:[\\/]/.test(path);
  if (!whole) return project ? { kind: 'file', project, path: path.replace(/^\.\//, '') } : null;
  const of = projects
    .filter((one) => one.path && path.startsWith(`${one.path.replace(/[\\/]+$/, '')}/`))
    .sort((a, b) => b.path.length - a.path.length)[0];
  if (of) return { kind: 'file', project: of.id, path: path.slice(of.path.replace(/[\\/]+$/, '').length + 1) };
  return { kind: 'machine', path };
}

/** The last part of a path: what a tab of it is called. */
export function fileName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

/** How much of a file a tab keeps in hand at most; past it, the oldest is let go of and read again on asking. */
export const KEPT = 4 * 1024 * 1024;

/** What a tab holds of a file: its words from a place, of how much there is. */
export interface Held {
  from: number;
  upto: number;
  size: number;
  text: string;
}

/**
 * What is held once a window arrives: put before what is held where it ends where that begins, after it where it begins
 * where that ends, and in its place otherwise. Past `most` characters, the far end from what arrived is let go of, at
 * a line's start.
 */
export function held(was: Held | null, came: Window, most = KEPT): Held {
  const text = came.text ?? '';
  let now: Held;
  if (was && came.upto === was.from && came.from < was.from) now = { from: came.from, upto: was.upto, size: came.size, text: text + was.text };
  else if (was && came.from === was.upto) now = { from: was.from, upto: came.upto, size: came.size, text: was.text + text };
  else now = { from: came.from, upto: came.upto, size: came.size, text };
  if (now.text.length <= most) return now;
  const before = was !== null && came.upto === was.from;
  if (before) {
    const cut = now.text.lastIndexOf('\n', most);
    const keep = cut > 0 ? cut + 1 : most;
    const gone = new TextEncoder().encode(now.text.slice(keep)).length;
    return { ...now, upto: now.upto - gone, text: now.text.slice(0, keep) };
  }
  const start = now.text.length - most;
  const line = now.text.indexOf('\n', start);
  const keep = line >= 0 && line + 1 < now.text.length ? line + 1 : start;
  const gone = new TextEncoder().encode(now.text.slice(0, keep)).length;
  return { ...now, from: now.from + gone, text: now.text.slice(keep) };
}

/** The most matches marked at once: past it they are counted and stepped through, marked only near the one shown. */
export const MOST_MARKED = 2000;

/** Where `sought` is in `text`, by where each begins, whatever its capitals; nothing for nothing sought. */
export function matches(text: string, sought: string): number[] {
  if (!sought) return [];
  const hay = text.toLowerCase();
  const needle = sought.toLowerCase();
  const found: number[] = [];
  for (let at = hay.indexOf(needle); at >= 0; at = hay.indexOf(needle, at + needle.length)) found.push(at);
  return found;
}

/** The match after (`step` 1) or before (-1) the one at `at`, round from one end to the other; -1 where there are none. */
export function stepped(count: number, at: number, step: 1 | -1): number {
  if (count === 0) return -1;
  if (at < 0) return step === 1 ? 0 : count - 1;
  return (at + step + count) % count;
}

/** The text cut where the matches are, a piece each: what lies between them, and each match with its number. */
export function pieces(text: string, found: number[], length: number, around: number): { text: string; match?: number }[] {
  const shown = found.length <= MOST_MARKED ? found.map((at, nth) => [at, nth] as const) : found.map((at, nth) => [at, nth] as const).slice(Math.max(0, around - MOST_MARKED / 2), Math.max(0, around - MOST_MARKED / 2) + MOST_MARKED);
  const out: { text: string; match?: number }[] = [];
  let last = 0;
  for (const [at, nth] of shown) {
    if (at < last) continue;
    if (at > last) out.push({ text: text.slice(last, at) });
    out.push({ text: text.slice(at, at + length), match: nth });
    last = at + length;
  }
  if (last < text.length) out.push({ text: text.slice(last) });
  return out;
}

/** How a reader is said: a group's by its name where it is known, and a scope as it is. */
export function readerSaid(reader: string, groups: readonly { id: string; name: string }[]): string {
  if (!reader.startsWith('group:')) return reader === 'admin' ? 'whoever manages the factory' : `whoever holds ${reader}`;
  const id = reader.slice('group:'.length);
  return `the members of ${groups.find((one) => one.id === id)?.name ?? id}`;
}
