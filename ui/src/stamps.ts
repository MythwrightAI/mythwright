// What every row has that nobody writes: when it was made and by whom,
// and when it was last edited and by whom, as Notion gives every database
// its Created time, Created by, Last edited time and Last edited by. The
// daemon keeps each as a column of the row (`kernel::stamped`), hands it
// beside what the row holds (`created`, `created_by`, `edited`,
// `edited_by`), and sorts and holds a window to them by those names.
//
// Here they are columns like any field (`stamped`: a field marked `stamp`,
// headed as Notion heads them), read from the row and never written; a
// view shows those it names (`stamps`), and one that names none because
// it was made before a view could is offered them, once.

import type { Field, Row, View } from './table.ts';
import { partsIn, timeIn, worn } from './clock.ts';
import type { Setting } from './clock.ts';
import { actorKind, conductorName } from './util.ts';

/** A row as the daemon hands it, with what it has that nobody writes. */
export type Stamped = Row & { created_by?: string | null; edited?: number | null; edited_by?: string | null };

/** The four, as columns: a field each, marked as one of them. In the order they are offered. */
export const STAMPS: Field[] = [
  { name: 'created', kind: 'time', of: [], required: false, stamp: true, label_chosen: 'Created' },
  { name: 'created_by', kind: 'actor', of: [], required: false, stamp: true, label_chosen: 'Created by' },
  { name: 'edited', kind: 'time', of: [], required: false, stamp: true, label_chosen: 'Last edited' },
  { name: 'edited_by', kind: 'actor', of: [], required: false, stamp: true, label_chosen: 'Last edited by' },
];

/** What a new view shows, where whoever makes it says nothing else. */
export const AT_FIRST = ['created', 'edited'];

/** Whether a field is one of the four. */
export function isStamp(field: Pick<Field, 'stamp'>): boolean {
  return field.stamp === true;
}

/** The four a table with these fields has under their own names: all of them, but one a field of its own is called. */
export function stampsOf(fields: Pick<Field, 'name'>[]): Field[] {
  return STAMPS.filter((stamp) => !fields.some((field) => field.name === stamp.name));
}

/** Those a view shows, in the order they are offered. */
export function stampsShown(view: Pick<View, 'stamps'> | undefined, fields: Pick<Field, 'name'>[]): Field[] {
  const said = view?.stamps ?? [];
  return stampsOf(fields).filter((stamp) => said.includes(stamp.name));
}

/** What a view says it shows once `name` is turned on or off: the rest as they were, in the order they are offered. */
export function turned(view: Pick<View, 'stamps'>, name: string, on: boolean): string[] {
  const now = new Set(view.stamps ?? []);
  if (on) now.add(name);
  else now.delete(name);
  return STAMPS.map((stamp) => stamp.name).filter((one) => now.has(one));
}

/** What a row has in a column: what it holds of a field, or of one of the four what the daemon handed beside. */
export function valueOf(row: Row, field: Pick<Field, 'name' | 'stamp'>): unknown {
  if (!field.stamp) return row.data[field.name];
  const value = (row as Stamped)[field.name as keyof Stamped];
  // A row from before the daemon kept when it was last edited says when it was last written.
  if (field.name === 'edited' && (value === undefined || value === null || value === 0)) return row.updated || null;
  return value === 0 ? null : (value ?? null);
}

/**
 * What the factory's bot is called, told by the store once it knows (`store.ts`): what a pipeline or a blueprint
 * keeping a table wrote is said as it. And what a project is called, by its id, which its conductor is named after.
 */
export const calling: { bot: string | null; project: (id: string) => string } = { bot: null, project: (id) => id };

/**
 * Somebody as one of the four names them, where nobody among the people does: the factory itself, a key, or what is
 * after the colon. A row the factory wrote for a pipeline or a blueprint that keeps its table (`system:Build times`,
 * `typed::through` in the daemon) is its bot's, with what it was written for after: `conductor · Build times`.
 */
export function whoSaid(actor: string, bot: string | null = calling.bot): string {
  if (actor.startsWith('system:') && actor.length > 7) return `${bot ?? 'the factory'} · ${actor.slice(7)}`;
  if (actor === 'system') return 'the factory';
  if (actor.startsWith('key:')) return 'a key';
  // A project's conductor is that project's and the bot's name (`Shop conductor`): its actor says only the project.
  if (actorKind(actor) === 'conductor') return conductorName(actor, bot ?? 'conductor', calling.project);
  return actor.slice(actor.indexOf(':') + 1);
}

/** How long ago a moment was, in a few words: `just now`, `5m ago`, `2h ago`, `3d ago`. */
export function since(ms: number, now = Date.now()): string {
  const passed = now - ms;
  if (passed < 45_000) return 'just now';
  if (passed < 3_600_000) return `${Math.max(1, Math.round(passed / 60_000))}m ago`;
  if (passed < 86_400_000) return `${Math.round(passed / 3_600_000)}h ago`;
  return `${Math.round(passed / 86_400_000)}d ago`;
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** A moment exactly, in the reader's zone as the history's times are: `29 Nov 2026, 10:07 PM MST`. */
export function exactly(ms: number, setting: Setting = worn.value): string {
  const at = partsIn(ms, setting.zone);
  return `${at.day} ${MONTHS[at.month - 1]} ${at.year}, ${timeIn(ms, setting)}`;
}

/** A quiet line on a card's face for one of the four: `Updated 2h ago`, `Created by Ada`. */
export function line(stamp: Pick<Field, 'name'>, value: unknown, named: (actor: string) => string, now = Date.now()): string | null {
  if (value === null || value === undefined || value === '') return null;
  if (stamp.name === 'created') return `Created ${since(Number(value), now)}`;
  if (stamp.name === 'edited') return `Updated ${since(Number(value), now)}`;
  if (stamp.name === 'created_by') return `Created by ${named(String(value))}`;
  if (stamp.name === 'edited_by') return `Edited by ${named(String(value))}`;
  return null;
}

/** How far back a view held to a time of the four reaches, each as the daemon says it (`kernel::stamped::SINCE`), and as the menu offers it: the last 90 days too, which a board's insights are read over (card 946). */
export const REACHES: { word: string; ms: number; says: string }[] = [
  { word: 'hour', ms: 3_600_000, says: 'in the last hour' },
  { word: 'day', ms: 86_400_000, says: 'in the last day' },
  { word: 'week', ms: 7 * 86_400_000, says: 'in the last week' },
  { word: 'month', ms: 30 * 86_400_000, says: 'in the last month' },
  { word: 'quarter', ms: 90 * 86_400_000, says: 'in the last 90 days' },
];

/** What a view held to somebody in one of the four says for whoever reads it. */
export const ME = 'me';

/** Who reads, as an event names them: told by the store once it knows (`store.ts`). */
export const reading: { actor: string | null } = { actor: null };

/**
 * Whether a row is shown by what a view is held to in one of the four, as
 * the daemon holds a window to it: a time by how far back the furthest of
 * the words reaches, somebody by who they are, `me` being `reader`.
 */
export function holds(row: Row, stamp: Pick<Field, 'name' | 'kind' | 'stamp'>, any: string[], reader: string | null = reading.actor, now = Date.now()): boolean {
  const value = valueOf(row, stamp);
  if (stamp.kind === 'time') {
    const back = Math.max(-1, ...REACHES.filter((one) => any.includes(one.word)).map((one) => one.ms));
    return back >= 0 && typeof value === 'number' && value >= now - back;
  }
  const wanted = any.map((one) => (one === ME ? reader : one));
  return typeof value === 'string' && wanted.includes(value);
}

/** The words of a hold on one of the four, as a view's head says it: `Last edited in the last day`, `Last edited by me`. */
export function heldSaid(stamp: Field, any: string[], named: (actor: string) => string): string {
  if (stamp.kind === 'time') {
    const widest = [...REACHES].reverse().find((one) => any.includes(one.word));
    return `${stamp.label_chosen} ${widest?.says ?? ''}`.trim();
  }
  return `${stamp.label_chosen} ${any.map((one) => (one === ME ? 'me' : named(one))).join(' or ')}`;
}

/** What a view can be held to by one of the four, as its column's menu offers it: how far back a time reaches; for somebody, the reader and whoever the rows name there, with what the view is held to now. */
export function holding(stamp: Field, rows: Row[], now: Record<string, string[]> | null | undefined): { field: Field; things: string[] } {
  if (stamp.kind === 'time') return { field: stamp, things: REACHES.map((one) => one.word) };
  const named = rows.map((row) => valueOf(row, stamp)).filter((one): one is string => typeof one === 'string' && one !== '');
  const things = new Set([ME, ...(now?.[stamp.name] ?? []), ...named.filter((one) => one !== reading.actor)]);
  return { field: stamp, things: [...things] };
}

/** A thing a view is held to by one of the four, in words: how far back, `Me`, or somebody by name. */
export function thingSaid(stamp: Pick<Field, 'kind'>, thing: string, named: (actor: string) => string): string {
  if (stamp.kind === 'time') return REACHES.find((one) => one.word === thing)?.says ?? thing;
  return thing === ME ? 'Me' : named(thing);
}

/** What the menu of one of the four says of whose it is. */
export const KEPT_SAID = 'Kept by the factory as each row is written; nobody fills it in';
