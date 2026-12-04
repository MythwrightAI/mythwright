// Small pure helpers: time, sizes, names.

import { timeIn, whenIn, worn } from './clock.ts';
import type { Setting } from './clock.ts';

/** A time as the reader has it written: `10:07 PM MDT` in their zone, or `22:07 MDT` on a clock of twenty-four hours (`clock.ts`). */
export function clock(ms: number, setting: Setting = worn.value): string {
  return timeIn(ms, setting);
}

/** The time today, `Mon 10:07 PM MDT` this week, `3 Nov 10:07 PM MDT` otherwise, each day the reader's. */
export function when(ms: number, now = Date.now(), setting: Setting = worn.value): string {
  return whenIn(ms, setting, now);
}

/** `850ms`, `4.2s`, `3m 05s`, `2h 10m`. */
export function duration(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return '-';
  if (ms < 1000) return `${Math.round(ms)}ms`;
  if (ms < 60_000) return `${(ms / 1000).toFixed(ms < 10_000 ? 1 : 0)}s`;
  if (ms < 3_600_000) return `${Math.floor(ms / 60_000)}m ${String(Math.floor((ms % 60_000) / 1000)).padStart(2, '0')}s`;
  return `${Math.floor(ms / 3_600_000)}h ${String(Math.floor((ms % 3_600_000) / 60_000)).padStart(2, '0')}m`;
}

/** A length of time as a card's times and a column of lengths say it: days and hours, hours and minutes, minutes, or under a minute. */
export function took(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return '-';
  const minutes = Math.floor(ms / 60_000);
  if (minutes < 1) return '<1m';
  if (minutes < 60) return `${minutes}m`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours}h ${String(minutes % 60).padStart(2, '0')}m`;
  return `${Math.floor(hours / 24)}d ${hours % 24}h`;
}

/** An amount of something that is not a length of time, as the daemon says what it is of: money with its sign, anything else its number; whole once it is large, and never fewer than two places below one. */
export function amount(value: number, unit: string): string {
  if (!Number.isFinite(value)) return '-';
  const size = Math.abs(value);
  const number = size >= 100 ? Math.round(value).toLocaleString('en-US') : size >= 1 ? value.toFixed(2) : value.toFixed(4).replace(/0{1,2}$/, '');
  return unit === 'usd' ? '$' + number : number;
}

export function ago(ms: number, now = Date.now()): string {
  const passed = now - ms;
  if (passed < 45_000) return 'just now';
  if (passed < 3_600_000) return `${Math.round(passed / 60_000)}m ago`;
  if (passed < 86_400_000) return `${Math.round(passed / 3_600_000)}h ago`;
  return `${Math.round(passed / 86_400_000)}d ago`;
}

export function percent(fraction: number): string {
  if (!Number.isFinite(fraction)) return '-';
  const value = fraction * 100;
  return `${value >= 10 || value === 0 ? value.toFixed(0) : value.toFixed(1)}%`;
}

export function megabytes(mb: number): string {
  return mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${Math.round(mb)} MB`;
}

export function count(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 10_000) return `${Math.round(n / 1000)}k`;
  return n.toLocaleString();
}

/** How much a search found, in a few words. As many as were asked for may not be all there are. */
export function found(hits: number, asked: number): string {
  if (hits === 0) return 'No results';
  if (hits >= asked) return `${asked} or more results`;
  return hits === 1 ? '1 result' : `${hits} results`;
}

/** The letters a face shows for somebody, of their name before what is said after it: `conductor · Build times`, `Ada (with the key builder)`. */
export function initials(name: string): string {
  const proper = name.split(/ · | \(/)[0]!.trim();
  const words = proper.split(/[\s\-_]+/).filter(Boolean);
  const letters = words.length > 1 ? `${words[0]![0]}${words[1]![0]}` : proper.slice(0, 2);
  return letters.toUpperCase();
}

/** What kind of somebody an actor is (`actorKind`). */
export type ActorKind = 'agent' | 'bot' | 'conductor' | 'council' | 'user' | 'system';

/**
 * `agent`, `bot`, `conductor`, `council`, `user` or `system`, from `agent:builder`, `conductor:shop`, `council:review`,
 * `user:acct_1`, `system`; what the factory wrote for something (`system:Build times`) is its bot's.
 */
export function actorKind(actor: string): ActorKind {
  if (actor.startsWith('agent:')) return 'agent';
  if (actor.startsWith('bot:') || (actor.startsWith('system:') && actor.length > 7)) return 'bot';
  if (actor.startsWith('conductor:')) return 'conductor';
  if (actor.startsWith('council:')) return 'council';
  if (actor.startsWith('user:')) return 'user';
  return 'system';
}

/**
 * Whether somebody of `kind` is a bot: one a channel's blueprint runs, the factory's own, or a project's conductor,
 * which is the factory's bot as it speaks in that project's channels. Each is shown, listed and asked as a bot is,
 * and none is a person.
 */
export function isBot(kind: string): boolean {
  return kind === 'bot' || kind === 'conductor';
}

/**
 * What a project's conductor (`conductor:<project>`) is called where nothing says its name: the project's name and
 * the factory's bot's (`Shop conductor`), as the daemon names it; the factory's own (`conductor:@`) is the bot.
 */
export function conductorName(actor: string, bot: string, projectName: (id: string) => string): string {
  const project = actor.slice(actor.indexOf(':') + 1);
  return project === '@' || project === '' ? bot : `${projectName(project) || project} ${bot}`;
}

/** The folder a path is in; the empty string for one at the top. */
export function parentOf(path: string): string {
  const slash = path.lastIndexOf('/');
  return slash < 0 ? '' : path.slice(0, slash);
}

/**
 * Where a copy of a file goes: beside it, called what it is called and
 * `-copy`, with a number where that is taken too. `taken` are the paths
 * there are. What a file's name ends in is kept, so that a copy of a
 * document is a document.
 */
export function copyOf(path: string, taken: string[]): string {
  const slash = path.lastIndexOf('/') + 1;
  const [folder, name] = [path.slice(0, slash), path.slice(slash)];
  const dot = name.lastIndexOf('.');
  const [stem, ending] = dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, ''];
  for (let nth = 1; ; nth += 1) {
    const copy = `${folder}${stem}-copy${nth > 1 ? `-${nth}` : ''}${ending}`;
    if (!taken.includes(copy)) return copy;
  }
}

/** A size in bytes, as people say it. */
export function fileSize(bytes: number): string {
  if (bytes < 1000) return `${bytes} B`;
  if (bytes < 1_000_000) return `${(bytes / 1000).toFixed(bytes < 10_000 ? 1 : 0)} kB`;
  return `${(bytes / 1_000_000).toFixed(bytes < 10_000_000 ? 1 : 0)} MB`;
}

export function classes(...names: (string | false | null | undefined)[]): string {
  return names.filter(Boolean).join(' ');
}

/** A step's id without its `for_each` index: `deploy[2]` is drawn on `deploy`. */
export function baseStep(step: string): string {
  const bracket = step.indexOf('[');
  return bracket < 0 ? step : step.slice(0, bracket);
}

export function show(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (typeof value === 'string') return value;
  return JSON.stringify(value, null, 2);
}

/** Whether a JSON value is worth showing: not null, and not an empty container. */
export function hasContent(value: unknown): boolean {
  if (value === null || value === undefined || value === '') return false;
  if (Array.isArray(value)) return value.length > 0;
  if (typeof value === 'object') return Object.keys(value as object).length > 0;
  return true;
}

/** `list` with `item` moved to sit before `before`, or to the end when there is no such place. */
export function reorder<T>(list: T[], item: T, before: T | null): T[] {
  if (!list.includes(item) || item === before) return list;
  const rest = list.filter((entry) => entry !== item);
  const at = before === null ? -1 : rest.indexOf(before);
  if (at < 0) return [...rest, item];
  return [...rest.slice(0, at), item, ...rest.slice(at)];
}

/** How an agent stands: in the middle of a turn, ready to be asked, or not running at all. */
export type AgentState = 'working' | 'idle' | 'stopped';

/** What an agent is doing now, from whether it is in a turn and whether it has a slot that is active. */
export function agentState(working: boolean, slot: { active: boolean } | undefined): AgentState {
  if (!slot?.active) return 'stopped';
  return working ? 'working' : 'idle';
}

/** Several of what one thing is called: `cards`, `processes`. */
export function many(what: string): string {
  return /(s|x|ch|sh)$/.test(what) ? `${what}es` : `${what}s`;
}
