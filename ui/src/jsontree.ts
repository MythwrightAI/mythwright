// A value read as JSON drawn as a tree (card 973), the pure part: what
// each line of it is, which are unfolded at first, what a value says on
// its line and what Copy gives. What draws it is `views/jsonview.tsx`.
//
// Each object and list is a branch, with its count of entries; each
// other value is a leaf, its key and its value on one line. The first two
// levels are unfolded; what a reader folds or unfolds is kept as the paths
// turned from how they start, as the side panel keeps its own.

/** How many entries of a branch are drawn before a line offers more, and how many more each press draws. */
export const FIRST = 200;

/** How deep the lines unfolded at first go: the top's entries and theirs. */
export const OPEN_TO = 2;

/** How long a value's text is on its line before it is cut: the line clips it too, and its whole is on hover and in Copy. */
export const SAYS_AT_MOST = 400;

/** A line of the tree: a branch (an object or a list) with its count, or a leaf with what its value says. */
export type JsonLine =
  | { kind: 'branch'; key: string; path: string; depth: number; list: boolean; count: number; value: unknown }
  | { kind: 'leaf'; key: string; path: string; depth: number; says: string; whole: string; type: 'string' | 'number' | 'boolean' | 'null' | 'other' };

/** Whether a value has a tree to draw: an object or a list with something in it. */
export function hasTree(value: unknown): boolean {
  return typeof value === 'object' && value !== null && Object.keys(value).length > 0;
}

/** A path's next step: by its key, which may hold anything, written so no two keys come to one path. */
const pathOf = (parent: string, key: string): string => `${parent}/${encodeURIComponent(key)}`;

/** The lines directly in `value` (an object's fields, a list's items by index), one level under `parent` at `depth`. */
export function linesIn(value: unknown, parent = '', depth = 1): JsonLine[] {
  if (typeof value !== 'object' || value === null) return [];
  return Object.entries(value as Record<string, unknown>).map(([key, one]) => lineOf(key, one, pathOf(parent, key), depth));
}

/** One entry as a line. */
export function lineOf(key: string, value: unknown, path: string, depth: number): JsonLine {
  if (typeof value === 'object' && value !== null) {
    const list = Array.isArray(value);
    return { kind: 'branch', key, path, depth, list, count: Object.keys(value).length, value };
  }
  const { says, whole, type } = leafOf(value);
  return { kind: 'leaf', key, path, depth, says, whole, type };
}

/** What a value that is no object or list says on its line, and in whole: a string in its quotes, its line breaks written as JSON writes them. */
export function leafOf(value: unknown): { says: string; whole: string; type: 'string' | 'number' | 'boolean' | 'null' | 'other' } {
  if (typeof value === 'string') {
    const written = JSON.stringify(value);
    return { says: written.length > SAYS_AT_MOST ? `${written.slice(0, SAYS_AT_MOST)}…` : written, whole: value, type: 'string' };
  }
  if (value === null) return { says: 'null', whole: 'null', type: 'null' };
  if (typeof value === 'number' || typeof value === 'boolean') return { says: String(value), whole: String(value), type: typeof value as 'number' | 'boolean' };
  const written = JSON.stringify(value) ?? String(value);
  return { says: written, whole: written, type: 'other' };
}

/** A branch's count, as it is written after its key: a list's in square brackets, an object's in braces. */
export function countSays(line: { list: boolean; count: number }): string {
  return line.list ? `[${line.count}]` : `{${line.count}}`;
}

/** Whether a branch at `depth` is unfolded: as it starts (the first `OPEN_TO` levels), unless the reader turned it. */
export function isOpen(path: string, depth: number, turned: ReadonlySet<string>): boolean {
  return depth <= OPEN_TO !== turned.has(path);
}

/** The paths turned once `path` is pressed: turned from how it starts, or back to it. */
export function turnedWith(turned: ReadonlySet<string>, path: string): Set<string> {
  const next = new Set(turned);
  if (!next.delete(path)) next.add(path);
  return next;
}

/** What Copy gives, whichever way the value is shown: its JSON, as a person reads it; a string as it is. */
export function copyOf(value: unknown): string {
  if (typeof value === 'string') return value;
  return JSON.stringify(value, null, 2) ?? String(value);
}

/** What a line offering more of a branch says. */
export function moreSays(left: number): string {
  return `${left.toLocaleString('en-US')} more`;
}

/** How a value is shown: as its text, or as a tree. */
export type Shown = 'raw' | 'tree';

/** How a value is shown as it was kept: a word not one of the two is Raw. */
export function shownOf(saved: string | null | undefined): Shown {
  return saved === 'tree' ? 'tree' : 'raw';
}
