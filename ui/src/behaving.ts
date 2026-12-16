// What a blueprint says of itself, in plain lines, for the page of an
// instance that runs one. A blueprint has no text to draw as a graph or
// to say in a summary: what it is given, what it is begun for, what it may
// do and what it may end with are what it says of itself (its meta, which
// the daemon hands with the instance), and what it did is the decisions
// each of its runs recorded, a step each. Its settings are asked in a
// form as an instance's params are (`paramsOf`). Nothing here asks the
// daemon.

import type { GraphParam, Json } from './api.ts';

/** One of a blueprint's settings. */
export interface Setting {
  name: string;
  kind: string;
  default?: unknown;
  sentence?: string;
  /** What a person reads it as where it is asked (`How many must approve`); its name, where none. */
  label?: string;
  /** The values it may have, where it says which. */
  choices?: unknown[];
}

/** Something a blueprint that stands is begun for. */
export interface Hears {
  name?: string;
  on?: string;
  every?: string | null;
  at?: string | null;
  where?: Record<string, unknown>;
  scope?: string | null;
  /** Why what it hears could not be filled from the process's own settings, where it could not (`runs::holes::hears_filled`). */
  unfilled?: string;
}

/** What a blueprint says of itself, as the daemon shows it (without its cases). */
export interface Meta {
  name: string;
  version: string;
  /** What it is, in a sentence of its own. */
  description?: string;
  takes?: Setting[];
  hears?: Hears[];
  does?: string[];
  ends?: string[];
  holds?: string[];
  one_at_a_time?: boolean;
  keeps_nothing?: boolean;
}

/** A part of what is said: a label, and its lines. */
export interface Said {
  label: string;
  lines: string[];
}

const word = (value: unknown): string => (typeof value === 'string' ? value : JSON.stringify(value));

const WHOSE: Record<string, string> = { own: ' (its own)', fleet: " (the factory's)", target: ' (what it is attached to)' };

/** One hole that is a setting and nothing else (`${params.topic}`): the setting's name. */
const SETTING = /^\$\{\s*params\.([A-Za-z_][\w-]*)\s*\}$/;

/**
 * What a blueprint hears, where it is written with a hole and nothing filled it (on a blueprint's own page, where no
 * process gives it settings): said in words, never as the hole (card 928). `what` is what the setting names.
 */
export function holeSaid(written: unknown, what: string): string {
  const text = word(written);
  if (!text.includes('${')) return text;
  const setting = SETTING.exec(text)?.[1];
  return setting ? `the ${what} its ${setting} setting names` : `the ${what} worked out from its settings`;
}

/** What a blueprint says of itself, a part a label, leaving out a part it says nothing in. */
export function saidOf(meta: Meta): Said[] {
  const parts: Said[] = [];
  const add = (label: string, lines: string[]) => lines.length > 0 && parts.push({ label, lines });
  add(
    'Takes',
    (meta.takes ?? []).map((one) => {
      const unless = one.default === undefined || one.default === null ? '' : one.default === '' ? ', empty unless said' : `, unless said ${word(one.default)}`;
      return `${one.name} (${one.kind}${unless})${one.sentence ? `: ${one.sentence}` : ''}`;
    }),
  );
  add(
    'Begun for',
    (meta.hears ?? []).map((one) => {
      // A process's own are filled from its settings by the daemon, as the runner fills them; one it could not fill says why.
      if (one.unfilled) return `What it hears cannot be worked out: ${one.unfilled.replaceAll('`', '')}`;
      const what = one.at ? `each day at ${holeSaid(one.at, 'time')}` : holeSaid(one.on ?? '', 'event');
      const where = Object.entries(one.where ?? {}).map(([field, value]) => `${field} ${holeSaid(value, 'value')}`);
      return `${what}${where.length ? ` where ${where.join(', ')}` : ''}${WHOSE[one.scope ?? ''] ?? ''}`;
    }),
  );
  add('May do', meta.does?.length ? [meta.does.join(', ')] : []);
  add('Holds', meta.holds?.length ? [meta.holds.join(', ')] : []);
  add('Ends with', meta.ends?.length ? [meta.ends.join(', ')] : []);
  const how = [
    ...(meta.one_at_a_time ? ['Its runs take turns, one after another.'] : []),
    ...(meta.keeps_nothing ? ['It keeps nothing as it goes: one stopped in the middle is begun again.'] : []),
  ];
  add('How it runs', how);
  return parts;
}

/** How many of its settings a blueprint's page shows before More settings: the needed ones always, then the first in its order. */
export const FIRST_SETTINGS = 5;

/** A setting's default as a value, or nothing where it has none and so must be given. */
export function defaultSaid(value: unknown): string | null {
  if (value === undefined || value === null) return null;
  if (value === '') return 'empty';
  if (Array.isArray(value)) return value.length === 0 ? 'none' : value.map(word).join(', ');
  if (typeof value === 'object') return Object.keys(value).length === 0 ? 'none' : JSON.stringify(value);
  return String(value);
}

/**
 * A blueprint's settings as its page lists them (card 857): those shown at once (every one that must be given, then the
 * rest in its order, `FIRST_SETTINGS` in all), and the rest under More settings, each in its order; both held to every
 * word of `typed`, in its name, kind or sentence.
 */
export function settingsShown(takes: Setting[], typed = ''): { first: Setting[]; more: Setting[] } {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  const says = (one: Setting) => words.every((part) => `${one.name} ${one.kind} ${one.sentence ?? ''}`.toLowerCase().includes(part));
  const needed = takes.filter((one) => defaultSaid(one.default) === null);
  const first = new Set([...needed, ...takes.filter((one) => !needed.includes(one))].slice(0, Math.max(FIRST_SETTINGS, needed.length)));
  return { first: takes.filter((one) => first.has(one) && says(one)), more: takes.filter((one) => !first.has(one) && says(one)) };
}

/** What a blueprint's page says it is written in, and what that means for changing it. */
export function writtenSaid(written: string | null | undefined): string {
  if (written === 'rust') return 'Written in Rust, as part of the core the program ships: it is changed by writing one of your own in JavaScript in its place.';
  if (written === 'javascript') return 'Written in JavaScript, which you may change.';
  return '';
}

/** A step of a run, as far as what a blueprint decided it as. */
export interface Decided {
  step: string;
  status: string;
  decided?: { do?: string } | null;
}

/** The action a step was decided as, where a blueprint decided it; nothing for a text's step. */
export function decidedAs(step: Pick<Decided, 'decided'>): string {
  return typeof step.decided?.do === 'string' ? step.decided.do : '';
}

/** How the form that asks a setting reads what is written in its box, by the setting's kind. */
const TYPES: Record<string, string> = { text: 'string', number: 'number', flag: 'bool', list: 'list', table: 'map' };

/**
 * A blueprint's settings as the form that asks them (`views/applying.tsx`)
 * takes them, in the order it says them: a box each, starting at its
 * default, and needed where it has none.
 */
export function paramsOf(takes: Setting[]): GraphParam[] {
  return takes.map((one) => ({
    name: one.name,
    type: TYPES[one.kind] ?? 'any',
    default: (one.default ?? null) as Json,
    required: one.default === undefined || one.default === null,
    description: one.sentence ?? null,
    choices: (one.choices ?? []) as Json[],
    ...(one.label ? { label: one.label } : {}),
  }));
}

/** What a blueprint is called whatever version an instance of it runs: `std/bot` of `std/bot@4`. */
export function nameOf(runs: string): string {
  return runs.replace(/@[^@/]+$/, '');
}
