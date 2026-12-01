// A request of the factory's own API saved to be sent again (`requests`
// in the daemon): what the API page's Saved section and Try work out of
// one, and nothing of the page itself. A saved request is a row of its
// project's `requests` table; each answer it was given is a row of
// `responses` naming it.
//
// `{{name}}` in a request is filled from an environment of its project.
// The page fills what it can show (a variable) to show what would be
// sent, and never a secret: a secret is filled by the daemon as it sends
// a saved request, and is written `{{name}}` in everything the page is
// handed.

import type { Param, Route } from './tryroute.ts';
import { fromSent, partsOf } from './tryroute.ts';

/** A saved request as its row says it. */
export interface SavedData {
  title: string;
  method: string;
  path: string;
  query?: string;
  headers?: string;
  body?: string;
  as?: string;
  folder?: string;
  notes?: string;
  environment?: string;
  /** What is checked of each answer, a check a line (`status is 200`, `$.data.title equals "Shop"`, `within 500 ms`). */
  checks?: string;
  answers?: string[];
}

/** A row of `requests` or `responses`, as the daemon hands one out. */
export interface Row<T> {
  id: string;
  project: string;
  number: number;
  data: T;
  created: number;
  created_by: string;
}

/** What one sending of a saved request came back with, as it was kept. */
export interface AnswerData {
  title: string;
  request?: string;
  status?: number;
  ms?: number;
  size?: number;
  body?: string;
  cut?: boolean;
  kind?: string;
  sent?: string;
  as?: string;
  environment?: string;
  /** What came of each of the request's checks, a line each (`passed: …`, `failed: …: why`); none where it checked nothing. */
  checks?: string[];
  /** Whether every check held; none where it checked nothing. */
  passed?: boolean;
}

export type SavedRequest = Row<SavedData>;
export type Kept = Row<AnswerData>;

/** Each name written as `{{name}}`, once each, in the order they come: as the daemon reads them (`environments::filled`). */
export function namesIn(text: string): string[] {
  const found: string[] = [];
  for (const one of text.matchAll(/\{\{\s*([A-Za-z0-9_.-]+)\s*\}\}/g)) if (!found.includes(one[1]!)) found.push(one[1]!);
  return found;
}

/** What `text` is with each variable it names filled, a secret left as its name, and the names that are neither. */
export function fillShown(text: string, vars: Record<string, unknown>, secrets: readonly string[]): { text: string; missing: string[]; secrets: string[] } {
  const missing: string[] = [];
  const named: string[] = [];
  const shown = text.replace(/\{\{\s*([A-Za-z0-9_.-]+)\s*\}\}/g, (whole, name: string) => {
    if (name in vars) {
      const value = vars[name];
      return typeof value === 'string' ? value : JSON.stringify(value);
    }
    if (secrets.includes(name)) {
      if (!named.includes(name)) named.push(name);
      return `{{${name}}}`;
    }
    if (!missing.includes(name)) missing.push(name);
    return whole;
  });
  return { text: shown, missing, secrets: named };
}

/** A query as a saved request keeps it: a parameter a line, `name=value`; one with no name is not kept. */
export function queryLines(params: readonly Param[]): string {
  return params
    .filter((one) => one.name.trim() !== '')
    .map((one) => `${one.name.trim()}=${one.value}`)
    .join('\n');
}

/** The parameters a saved request's query lines say. */
export function paramsOf(lines: string | undefined): Param[] {
  return (lines ?? '')
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const at = line.indexOf('=');
      return at < 0 ? { name: line, value: '' } : { name: line.slice(0, at), value: line.slice(at + 1) };
    });
}

/** The route a saved request is a request of, with its path's parts as they are written there: the first whose method and path fit. */
export function routeOf(saved: Pick<SavedData, 'method' | 'path'>, routes: readonly Route[]): { route: Route; values: Record<string, string> } | null {
  for (const route of routes) {
    if (route.method !== saved.method) continue;
    const { values } = fromSent(route.path, saved.path);
    if (partsOf(route.path).every((part) => values[part.name] !== undefined) && (partsOf(route.path).length > 0 || route.path === saved.path)) return { route, values };
  }
  return null;
}

/** Saved requests by folder: each folder in order of its name, the one of none first, each request in the order it was made. */
export function byFolder(saved: readonly SavedRequest[]): [string, SavedRequest[]][] {
  const folders = new Map<string, SavedRequest[]>();
  for (const one of saved) {
    const folder = (one.data.folder ?? '').trim();
    folders.set(folder, [...(folders.get(folder) ?? []), one]);
  }
  return [...folders.entries()].sort(([a], [b]) => (a === '' ? -1 : b === '' ? 1 : a.localeCompare(b)));
}

/** One way two JSON values differ: where, and what it was and is. */
export interface Change {
  /** Where, from the top: `$`, `$.items[0].title`. */
  at: string;
  kind: 'added' | 'removed' | 'changed';
  was?: unknown;
  now?: unknown;
}

const isObject = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === 'object' && !Array.isArray(value);

/** How `now` differs from `was`, each place once, deepest where they differ: an object key by key, a list place by place. */
export function jsonDiff(was: unknown, now: unknown, at = '$'): Change[] {
  if (isObject(was) && isObject(now)) {
    const keys = [...new Set([...Object.keys(was), ...Object.keys(now)])];
    return keys.flatMap((key) => {
      const where = /^[A-Za-z_$][\w$]*$/.test(key) ? `${at}.${key}` : `${at}[${JSON.stringify(key)}]`;
      if (!(key in now)) return [{ at: where, kind: 'removed' as const, was: was[key] }];
      if (!(key in was)) return [{ at: where, kind: 'added' as const, now: now[key] }];
      return jsonDiff(was[key], now[key], where);
    });
  }
  if (Array.isArray(was) && Array.isArray(now)) {
    const changes: Change[] = [];
    for (let index = 0; index < Math.max(was.length, now.length); index++) {
      const where = `${at}[${index}]`;
      if (index >= now.length) changes.push({ at: where, kind: 'removed', was: was[index] });
      else if (index >= was.length) changes.push({ at: where, kind: 'added', now: now[index] });
      else changes.push(...jsonDiff(was[index], now[index], where));
    }
    return changes;
  }
  return Object.is(was, now) || JSON.stringify(was) === JSON.stringify(now) ? [] : [{ at, kind: 'changed', was, now }];
}

/** Two answers' bodies compared: as JSON where both are, else whether their text is the same. */
export function compared(was: string, now: string): { json: boolean; changes: Change[] } {
  try {
    return { json: true, changes: jsonDiff(JSON.parse(was), JSON.parse(now)) };
  } catch {
    return { json: false, changes: was === now ? [] : [{ at: '$', kind: 'changed', was, now }] };
  }
}

/** What answers' lines are drawn as: a value short enough to read on one line. */
export function brief(value: unknown, most = 80): string {
  const text = value === undefined ? '' : (JSON.stringify(value) ?? String(value));
  return text.length > most ? `${text.slice(0, most - 1)}…` : text;
}

/** One check's line as an answer keeps it, read: whether it passed, the check, and why it failed where it did. */
export interface CheckCame {
  passed: boolean;
  check: string;
  why?: string;
}

/** A kept line of what came of a check (`passed: status is 200`, `failed: status is 200: it was 404`), read. */
export function checkCame(line: string): CheckCame {
  if (line.startsWith('passed: ')) return { passed: true, check: line.slice('passed: '.length) };
  const rest = line.startsWith('failed: ') ? line.slice('failed: '.length) : line;
  // Why it failed is said after the last `: ` that a check could not hold: one said `: it was`, `: it took`, `: nothing is at`, `: what came back`.
  const at = rest.search(/: (it was|it took|nothing is at|what came back|the pattern) /);
  return at < 0 ? { passed: false, check: rest } : { passed: false, check: rest.slice(0, at), why: rest.slice(at + 2) };
}

/** What an answer's checks came to, in a few words: `3 of 3 checks passed`; nothing where it checked nothing. */
export function checksSaid(data: Pick<AnswerData, 'checks'>): string | null {
  const lines = data.checks ?? [];
  if (lines.length === 0) return null;
  const passed = lines.filter((line) => checkCame(line).passed).length;
  return `${passed} of ${lines.length} ${lines.length === 1 ? 'check' : 'checks'} passed`;
}

/** What came back from a saved request sent through the daemon, each secret written as its name. */
export interface SentAnswer {
  status: number;
  ms: number;
  size: number;
  headers: [string, string][];
  text: string;
  cut: boolean;
  /** Who it was sent as, by name. */
  as: string;
  /** What was sent: its method and path, each secret written as its name. */
  sent: string;
  /** What came of each of its checks, a line each, and whether every one held: nothing where it checks nothing. */
  checks: string[];
  passed: boolean | null;
}
