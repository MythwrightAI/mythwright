// Who is on a topic's page with you, as Google Docs says it: their faces in
// the head, each in a colour of their own, and where they are; and which
// page of those writing a document saves it (`views/topiclive.tsx`,
// `views/topicdoc.tsx`). The daemon holds who is here in memory alone
// (`topics::live`) and says it as `topic.live.here`. Nothing of the page is
// here, so that its cases can read it (`topiclive.test.ts`).

import { INKS } from './inks.ts';
import type { Ink } from './inks.ts';

/** A page open on the topic, as the daemon says it. */
export interface Present {
  client: string;
  by: string;
  name: string;
  /** The document their cursor is in, and where it and their selection's other end are, at `version`. */
  field: string | null;
  anchor: number | null;
  head: number | null;
  version: number;
  agent: boolean;
  writes: boolean;
}

const num = (value: unknown): number | null => (typeof value === 'number' && Number.isFinite(value) ? value : null);

/** A page open on the topic, of what the daemon said, or nothing where it said none. */
export function presentOf(value: unknown): Present | null {
  const one = (value ?? {}) as Record<string, unknown>;
  if (typeof one.client !== 'string' || typeof one.by !== 'string') return null;
  return {
    client: one.client,
    by: one.by,
    name: typeof one.name === 'string' && one.name ? one.name : one.by,
    field: typeof one.field === 'string' ? one.field : null,
    anchor: num(one.anchor),
    head: num(one.head),
    version: num(one.version) ?? 0,
    agent: one.agent === true,
    writes: one.writes === true,
  };
}

/** Who is here once `said` is heard: in place of what that page said before, or gone. */
export function withHere(all: Present[], said: Present, gone: boolean): Present[] {
  const others = all.filter((one) => one.client !== said.client);
  return gone ? others : [...others, said].sort((one, other) => (one.client < other.client ? -1 : one.client > other.client ? 1 : 0));
}

/** The colour somebody is drawn in, the same on every page: a colour of the palette by their name as an actor. */
export function inkFor(actor: string): Ink {
  let hash = 0;
  for (const letter of actor) hash = (hash * 31 + letter.codePointAt(0)!) >>> 0;
  return INKS[hash % INKS.length]!;
}

/**
 * The colours of everybody on a page, told apart: each of `actors` the
 * first colour not taken from its own (`inkFor`) on, taken in the order of
 * their names, so that every page with the same people draws each alike,
 * and two are the same colour only where there are more people than colours.
 */
export function inksOf(actors: string[]): Map<string, Ink> {
  const all = [...new Set(actors)].sort();
  const taken = new Set<Ink>();
  const inks = new Map<string, Ink>();
  for (const actor of all) {
    const own = INKS.indexOf(inkFor(actor));
    let ink = INKS[own]!;
    for (let step = 0; step < INKS.length && taken.has(ink); step++) ink = INKS[(own + step + 1) % INKS.length]!;
    taken.add(ink);
    inks.set(actor, ink);
  }
  return inks;
}

/** The theme's colour for a colour of the palette, as `inks.css` draws it. */
export const INK_VAR: Record<Ink, string> = {
  grey: 'var(--faint)',
  amber: 'var(--card)',
  green: 'var(--ok)',
  blue: 'var(--info)',
  red: 'var(--bad)',
  purple: 'var(--agent)',
  rose: 'color-mix(in srgb, var(--info), var(--bad))',
  olive: 'color-mix(in srgb, var(--ok), var(--card))',
};

/**
 * Whether the page `me` is the one that saves what is written together: of
 * the pages here that may write it, the first by name, `me` among them where
 * it may. Every page works it out alike from who is here, so that one saves.
 */
export function leads(all: Present[], me: string, writes: boolean): boolean {
  if (!writes) return false;
  const writers = all.filter((one) => one.writes && !one.agent).map((one) => one.client);
  if (!writers.includes(me)) writers.push(me);
  writers.sort();
  return writers[0] === me;
}

/** A face at the head: somebody else here, once however many pages they have open, and what they are doing. */
export interface Face {
  by: string;
  name: string;
  ink: Ink;
  agent: boolean;
  /** Said when it is pointed at. */
  said: string;
}

/** What somebody's cursor in a document comes to in words. */
const whereSaid = (field: string | null) => (field === 'summary' ? 'the summary' : field === 'body' ? 'the article' : field === 'page' ? 'the page' : null);

/** The faces of everybody else here, in the order they came, one each: editing where one of their pages has its cursor in a document. */
export function facesOf(all: Present[], me: string, myBy: string): Face[] {
  const faces = new Map<string, Face>();
  const inks = inksOf([myBy, ...all.map((one) => one.by)]);
  for (const one of all) {
    if (one.client === me || one.by === myBy) continue;
    const where = whereSaid(one.field);
    const said = `${one.name}${one.agent ? ' (an agent)' : ''}, ${where ? `editing ${where}` : 'viewing'}`;
    const was = faces.get(one.by);
    if (!was || (where && was.said.endsWith('viewing'))) faces.set(one.by, { by: one.by, name: one.name, ink: inks.get(one.by)!, agent: one.agent, said });
  }
  return [...faces.values()];
}

/** What stands for somebody in a face: the first letters of their first two names. */
export function initialsOf(name: string): string {
  const words = name.split(/\s+/).filter(Boolean);
  return (words.length > 1 ? `${words[0]![0]}${words[1]![0]}` : (words[0] ?? '?').slice(0, 2)).toUpperCase();
}
