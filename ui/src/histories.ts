// Everything's history in one place, as the daemon reads it (`GET
// /api/history`, `analytics::history`): every line of every record's
// history the reader may read, newest first, a window at a time. What is
// worked out here is of plain values, with its cases in
// `histories.test.ts`: what the page's choice asks for, what is heard
// that may be a line of it, how windows read anew join those kept, and
// where a line's record and table open.

import { call } from './api.ts';
import type { FleetEvent } from './api.ts';
import type { Paged } from './drawerpage.ts';
import type { Shown } from './narrowing.ts';
import type { Tab } from './tab.ts';

/** One line of everything's history. */
export interface HistoryLine {
  seq: number;
  ts: number;
  record: string;
  /** What its record is called now, where it still is and has a title. */
  title: string | null;
  /** Its project, or `@` for the factory's own pages. */
  project: string;
  table: string;
  /** What its table is called for people, where it is called anything. */
  table_title: string | null;
  /** The kind of thing it is of: `cards`, `rows`, `documents`, `pages`, `settings`, `agents`, `environments`. */
  thing: string;
  /** The kind of change, as a table's activity says it: `made`, `moved`, `commented`… */
  change: string;
  /** A document's path in its project. */
  path: string | null;
  topic: string;
  /** Whom it is credited to: `user:…`, `agent:…`, or `system` for the factory's bot. */
  actor: string;
  who: string;
  said: string;
}

export interface Histories {
  lines: HistoryLine[];
  next: string | null;
  /** Every kind of thing, each with how it is said. */
  things: [string, string][];
}

/** What the History is held to beside where it is of. */
export interface Asked {
  by?: string;
  kind?: string;
  words?: string;
}

/** Where the History is of, as the daemon is asked: everything, a project, or a workspace (its projects and its pages). */
export type Where = { project?: string; workspace?: string };

/**
 * What the page's choice asks of the daemon: nothing while it is not
 * known which workspace the side panel is of; everything; the one project
 * chosen; else the workspace, which is its projects and its pages.
 */
export function whereOf(shown: Shown): Where | null {
  if (shown.kind === 'waiting') return null;
  if (shown.kind === 'everything') return {};
  return shown.project ? { project: shown.project } : { workspace: shown.space };
}

/** A query of a window, in a fixed order, leaving out what says nothing. */
export function queryOf(where: Where, asked: Asked, before?: string | null, limit?: number): string {
  const said: [string, string | number | undefined | null][] = [
    ['project', where.project],
    ['workspace', where.workspace],
    ['by', asked.by],
    ['kind', asked.kind],
    ['q', asked.words?.trim()],
    ['before', before],
    ['limit', limit],
  ];
  const parts = said.filter(([, value]) => value !== undefined && value !== null && value !== '').map(([name, value]) => `${name}=${encodeURIComponent(String(value))}`);
  return parts.length ? `?${parts.join('&')}` : '';
}

/** A window of the History: the newest, or the one after `before`. */
export const readHistory = (where: Where, asked: Asked, before?: string | null, limit = 50) => call<Histories>('GET', `/history${queryOf(where, asked, before, limit)}`);

/** What a line is known by: its record and its event's number, which no other line has both of. */
export const keyOf = (line: Pick<HistoryLine, 'record' | 'seq'>) => `${line.record}#${line.seq}`;

/** A window read anew from the newest, over the lines kept: each line once, newest first. */
export function joined(fresh: HistoryLine[], kept: HistoryLine[]): HistoryLine[] {
  const seen = new Set(fresh.map(keyOf));
  const all = [...fresh, ...kept.filter((line) => !seen.has(keyOf(line)))];
  return all.sort((one, other) => other.ts - one.ts || other.seq - one.seq || (other.record < one.record ? -1 : other.record > one.record ? 1 : 0));
}

/**
 * Whether something said may be a line the History shows, where it shows
 * `projects` (every project where nothing is said): a line written in a
 * record's history, of one of those projects or of the factory's own
 * pages, which may be in any of them. Whatever else is said is not heard.
 */
export function heard(event: Pick<FleetEvent, 'topic' | 'data'>, projects: readonly string[] | null): boolean {
  if (event.topic !== 'collection.history') return false;
  const project = typeof event.data?.project === 'string' ? event.data.project : null;
  return projects === null || project === '@' || (project !== null && projects.includes(project));
}

/** Where a line's record opens: a card on its board, a page as itself, a document in its library, a row over its table. */
export function pagedOf(line: HistoryLine): Paged | null {
  if (line.thing === 'pages') return line.table === 'topics' ? { tab: { kind: 'topic', id: line.record } } : null;
  if (line.thing === 'cards') return { tab: { kind: 'board', project: line.project }, card: line.record };
  if (line.thing === 'documents') return line.path ? { tab: { kind: 'file', project: line.project, path: line.path } } : null;
  return { tab: { kind: 'table', project: line.project, name: line.table }, row: line.record };
}

/** Where a line's table opens: a board, a library, or a table; the factory's pages have no table to open. */
export function tableTabOf(line: HistoryLine): Tab | null {
  if (line.project === '@') return null;
  if (line.thing === 'cards') return { kind: 'board', project: line.project };
  if (line.thing === 'documents') return { kind: 'library', project: line.project, name: line.table };
  return { kind: 'table', project: line.project, name: line.table };
}

/** What a line's table is called: the board, a page, or a table as people know it. */
export function tableSaid(line: HistoryLine): string {
  if (line.project === '@') return line.table === 'topics' ? 'Pages' : line.table_title || line.table;
  if (line.thing === 'cards') return 'Board';
  return line.table_title || line.table;
}

/** Who is offered to hold the History to: whoever asks first, then people, agents and the factory's bot, each once, by name. */
export function offered(me: string | null, people: { actor: string; name: string }[], agents: string[], bot: string | null): { actor: string; name: string }[] {
  const all: { actor: string; name: string }[] = [];
  const add = (actor: string, name: string) => void (all.some((one) => one.actor === actor) || all.push({ actor, name }));
  if (me) add(me, 'Me');
  for (const one of [...people].sort((a, b) => a.name.localeCompare(b.name))) add(one.actor, one.name);
  for (const name of [...agents].sort()) add(`agent:${name}`, name);
  if (bot) add('system', bot);
  return all;
}
