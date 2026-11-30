// A table's Analytics, as the daemon reads it (`analytics`): everything
// that happened to its records a window at a time
// (`GET /api/collections/<project>/<table>/activity`), who looked at it and
// who did what (`…/analytics`), and whether views are kept
// (`/api/me/views`). What is worked out here is of plain values, with its
// cases in `analytics.test.ts`: what is asked, the days a chart is drawn
// over, how the counts are sorted, and which events are the table's.
//
// Counted, never scored: nothing here ranks anybody by a formula, and the
// counts are in whatever order whoever reads them chose.

import { call } from './api.ts';
import type { Tab } from './tab.ts';

/** One line of the feed. */
export interface FeedLine {
  seq: number;
  ts: number;
  record: string;
  title: string | null;
  topic: string;
  kind: string;
  actor: string;
  who: string;
  said: string;
}

export interface Feed {
  lines: FeedLine[];
  next: string | null;
  /** The board's last column, which a card is finished in; nothing for a table that is no board. */
  finished: string | null;
  kinds: [string, string][];
}

export interface Viewer {
  viewer: string;
  who: string;
  views: number;
  last: number;
}

export interface Day {
  day: string;
  views: number;
  viewers: number;
}

export interface Counted {
  actor: string;
  who: string;
  made: number;
  moved: number;
  finished: number;
  changed: number;
  commented: number;
  lines: number;
  last: number;
}

export interface Summary {
  since: number;
  until: number;
  finished: string | null;
  views: { kept: boolean; own: boolean; viewers: Viewer[]; days: Day[] };
  counts: Counted[];
}

export interface ViewsKept {
  kept: boolean;
  own: boolean;
  may: boolean;
}

/** What the feed is held to. */
export interface Held {
  by?: string;
  kind?: string;
  record?: string;
  since?: number;
}

/** The spans offered, each with how far back it reaches; nothing for all of it. */
export const SPANS: [string, string, number | null][] = [
  ['7d', 'Last 7 days', 7],
  ['30d', 'Last 30 days', 30],
  ['90d', 'Last 90 days', 90],
  ['all', 'All time', null],
];

const DAY = 86_400_000;

/** When a span begins, as of `now`: 0 for all of it. */
export function sinceOf(span: string, now: number): number {
  const days = SPANS.find(([word]) => word === span)?.[2];
  return days === undefined || days === null ? 0 : now - days * DAY;
}

/** A query of what is held, in a fixed order, leaving out what says nothing. */
export function query(asked: Record<string, string | number | undefined>): string {
  const said = Object.entries(asked)
    .filter(([, value]) => value !== undefined && value !== '')
    .map(([name, value]) => `${name}=${encodeURIComponent(String(value))}`);
  return said.length ? `?${said.join('&')}` : '';
}

const base = (project: string, name: string) => `/collections/${encodeURIComponent(project)}/${encodeURIComponent(name)}`;

/** A window of the feed: the newest, or the one after `before`. */
export const readFeed = (project: string, name: string, held: Held, before?: string, limit = 50) =>
  call<Feed>('GET', `${base(project, name)}/activity${query({ by: held.by, kind: held.kind, record: held.record, since: held.since, before, limit })}`);

/** How many minutes this browser's clock is ahead of the factory's own days, which are counted from the start of 1970. */
export const offsetHere = (at = Date.now()) => -new Date(at).getTimezoneOffset();

export const readSummary = (project: string, name: string, since: number) =>
  call<Summary>('GET', `${base(project, name)}/analytics${query({ since, offset: offsetHere() })}`);

/** Tells the daemon the client showed a table, or its record `record`: nothing comes of a failure. */
export function sayViewed(project: string, name: string, record?: string): void {
  void call('POST', `${base(project, name)}/viewed`, record ? { record } : {}).catch(() => {});
}

export const viewsKept = () => call<ViewsKept>('GET', '/me/views');
export const keepOwnViews = (keep: boolean) => call<ViewsKept>('PUT', '/me/views', { keep });
export const keepViews = (kept: boolean) => call<ViewsKept>('PUT', '/system/views', { kept });

/** The day `ts` is in, as the daemon writes it for a clock `offset` minutes ahead: `2026-11-30`. */
export function dayOf(ts: number, offset: number): string {
  const day = Math.floor((ts + offset * 60_000) / DAY);
  return new Date(day * DAY).toISOString().slice(0, 10);
}

/** Every day from `since` to `until`, each with what was counted on it and nothing where nothing was. */
export function everyDay(days: Day[], since: number, until: number, offset: number, most = 400): Day[] {
  const counted = new Map(days.map((one) => [one.day, one]));
  // All of it begins at the first day anybody looked.
  const first = since > 0 ? dayOf(since, offset) : (days[0]?.day ?? dayOf(until, offset));
  const last = dayOf(until, offset);
  const all: Day[] = [];
  for (let at = Date.parse(`${first}T00:00:00Z`); all.length < most; at += DAY) {
    const day = new Date(at).toISOString().slice(0, 10);
    all.push(counted.get(day) ?? { day, views: 0, viewers: 0 });
    if (day >= last) break;
  }
  return all;
}

/** What the counts are sorted by: a column, and which way. */
export interface Sorted {
  by: keyof Counted;
  down: boolean;
}

/** The counts sorted as asked: nothing asked leaves them as answered, who did anything last first. */
export function sortCounts(counts: Counted[], sorted: Sorted | null): Counted[] {
  if (!sorted) return counts;
  const { by, down } = sorted;
  return [...counts].sort((a, b) => {
    const [x, y] = [a[by], b[by]];
    const order = typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y));
    return (down ? -order : order) || a.who.localeCompare(b.who);
  });
}

/** What pressing a column's head does: sorts by it, most first; pressed again, least first; again, as answered. */
export function nextSort(now: Sorted | null, by: keyof Counted): Sorted | null {
  if (!now || now.by !== by) return { by, down: by !== 'who' };
  if (now.down === (by !== 'who')) return { by, down: !now.down };
  return null;
}

/** Whom the feed may be held to: everybody counted, by name, each once. */
export function whoOf(counts: Counted[]): { actor: string; who: string }[] {
  return [...counts].sort((a, b) => a.who.localeCompare(b.who)).map(({ actor, who }) => ({ actor, who }));
}

/** The newest window read again put before what was read on from it: each line once, newest first. */
export function joined(fresh: FeedLine[], kept: FeedLine[]): FeedLine[] {
  const seen = new Set(fresh.map((line) => line.seq));
  return [...fresh, ...kept.filter((line) => !seen.has(line.seq))].sort((a, b) => b.ts - a.ts || b.seq - a.seq);
}

/** Whether an event is news of the table's history or its views. */
export function isOurs(event: { topic: string; data?: Record<string, unknown> }, project: string, name: string): boolean {
  const data = event.data ?? {};
  if (event.topic === 'collection.history') return data.project === project && data.name === name;
  if (event.topic === 'collection.viewed') return data.project === project && data.collection === name;
  return false;
}

/** The table a page is of whose Analytics its head offers, and whether as a button of its own (a board) or a line of its gear. */
export function analysedOf(tab: Tab): { project: string; name: string; button: boolean } | null {
  switch (tab.kind) {
    case 'board':
      return { project: tab.project, name: 'board', button: true };
    case 'table':
    case 'library':
      return { project: tab.project, name: tab.name, button: false };
    default:
      return null;
  }
}

/**
 * Who a row of the counts or of who looked is, as a face draws them and in a word: the factory's bot, which history
 * credits as `system`, by its own face (`bot:<name>`, as the Members page's Bots tab and a column's rules draw it).
 */
export function faceOf(actor: string, who: string): { actor: string; word: 'bot' | 'agent' | null } {
  if (actor === 'system') return { actor: `bot:${who}`, word: 'bot' };
  return { actor, word: actor.startsWith('agent:') ? 'agent' : null };
}

/** A number of things, said. */
export function counted(count: number, one: string, many = `${one}s`): string {
  return `${count} ${count === 1 ? one : many}`;
}
