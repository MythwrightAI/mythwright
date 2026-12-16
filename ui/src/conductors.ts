// The conductors, made visible: what looks after the processes of a
// project, or of nobody's (the factory's conductor), as Activity's
// Processes and a conductor's own page show them.
//
// The Processes tree is rooted at the factory's conductor: under it each
// project's conductor and what was applied for no project; under a
// project's conductor what it looks after (and what of its project nothing
// looks after, so that the tree has one root); under each, the children
// it started, by `parent`, as before conductors. Narrowed to a project,
// the factory's conductor is not among what was read, and the tree is
// rooted at that project's conductor. A process whose conductor failed
// says what was decided of it in words.
//
// These are functions of plain values, with their cases in
// `conductors.test.ts`: `views/processes.tsx` and `views/conductor.tsx`
// draw what they come to.

import type { FleetEvent, Instance } from './api.ts';
import type { Done } from './botdone.ts';
import type { Line } from './log.ts';

/** How the factory's own conductor is written where a project's id would be: no project can be called so. */
export const FACTORY = '@';

/** The blueprint every conductor runs. */
export const CONDUCTOR = 'std/conductor';

/** What each conductor applies as itself, at the top of its place, to keep its runs (`std/runs-kept`, card 1041). */
export const RUNS_KEPT = 'std/runs-kept';

/**
 * Whether a blueprint is one every project runs of its own, its conductor's: the conductor and what keeps its runs.
 * A project that runs only these has nothing of its own running yet.
 */
export function everyProjectRuns(name: string): boolean {
  return name === CONDUCTOR || name === RUNS_KEPT;
}

/** The label a conductor's process carries, as its blueprint says. */
export const CONDUCTOR_LABEL = 'conductor';

/** Each conductor, as `GET /api/conductors` lists it, the factory's first. */
export interface Conducting {
  /** Its project, or `@` for the factory's. */
  project: string;
  /** Its process, by id. */
  process: string;
  /** Who it acts as: `conductor:<project>`. */
  actor: string;
  /** How many processes it looks after. */
  looks_after: number;
}

/** A process as a conductor's page lists it. */
export interface Looked {
  id: string;
  blueprint: string;
  key: string;
  project: string | null;
  status: Instance['status'];
  supervisor?: string | null;
  /** What was decided of its failure, where the daemon says it. */
  decided?: Instance['decided'];
  created: number;
  updated: number;
}

/** One conductor, as `GET /api/conductors/{project}` says it. */
export interface ConductorRead {
  project: string;
  process: Looked | null;
  actor: string | null;
  /** What it looks after now. */
  looks_after: Looked[];
  /** What of its project nothing live looks after. */
  unlooked: Looked[];
  /** What of what it looks after failed and is not decided yet: normally nothing. */
  undecided: Looked[];
  /** What failed on its first run: decided nothing, as it never stood. */
  failed_first: Looked[];
  /** What failed before conductors first ran here, which is never decided. */
  failed_before: Looked[];
}

/** A blueprint's name without the version it runs at: `std/fill@3` is `std/fill`. */
export const unversioned = (blueprint: string): string => blueprint.replace(/@[^@/]+$/, '');

/** Whether a process acts as a conductor: it runs the conductors' blueprint, or carries their label. */
export function isConductor(one: Pick<Instance, 'blueprint'> & { labels?: unknown }): boolean {
  return unversioned(one.blueprint) === CONDUCTOR || (Array.isArray(one.labels) && one.labels.includes(CONDUCTOR_LABEL));
}

/** Where a conductor's process is the conductor of: its project, or `@` for the factory's. */
export const placeOf = (one: Pick<Instance, 'project'>): string => one.project ?? FACTORY;

/** Who the conductor of a place acts as: `conductor:shop`, `conductor:@`. */
export const conductorActor = (place: string | null): string => `conductor:${place ?? FACTORY}`;

/** The place a conductor's actor is of: `shop` of `conductor:shop`, `@` of the factory's; nothing of any other actor. */
export function placeOfActor(actor: string): string | null {
  return actor.startsWith('conductor:') ? actor.slice('conductor:'.length) || FACTORY : null;
}

const live = (one: Pick<Instance, 'status'>) => one.status === 'starting' || one.status === 'active';

/** The conductor of each place among `processes`: the live one, else the one last changed. */
export function conductorsOf<T extends Pick<Instance, 'id' | 'blueprint' | 'project' | 'status' | 'updated'>>(processes: readonly T[]): Map<string, T> {
  const found = new Map<string, T>();
  for (const one of processes) {
    if (!isConductor(one)) continue;
    const was = found.get(placeOf(one));
    if (!was || (live(one) && !live(was)) || (live(one) === live(was) && one.updated > was.updated)) found.set(placeOf(one), one);
  }
  return found;
}

/** A process as the tree has it: what it is under (none at a root) and how deep. */
export interface Rooted<T> {
  instance: T;
  under: string | null;
  depth: number;
}

type Treed = Pick<Instance, 'id' | 'blueprint' | 'project' | 'status' | 'updated' | 'parent' | 'supervisor'>;

/**
 * What each process is under in the tree: what started it, where that is listed; else the conductor that looks after
 * it; else a project's conductor is under the factory's, and anything else under its project's conductor or, of no
 * project or where that is not listed, the factory's. The factory's conductor, and anything where none of those is
 * listed, is at a root.
 */
export function underOf<T extends Treed>(processes: readonly T[]): Map<string, string | null> {
  const listed = new Set(processes.map((one) => one.id));
  const conductors = conductorsOf(processes);
  const factory = conductors.get(FACTORY)?.id ?? null;
  const other = (id: string | null | undefined, self: string) => (id && id !== self && listed.has(id) ? id : null);
  const under = new Map<string, string | null>();
  for (const one of processes) {
    const parent = other(one.parent, one.id);
    if (parent) {
      under.set(one.id, parent);
      continue;
    }
    if (isConductor(one) && one.project === null) {
      under.set(one.id, null);
      continue;
    }
    const looking = other(one.supervisor, one.id);
    if (looking) {
      under.set(one.id, looking);
      continue;
    }
    const own = isConductor(one) || one.project === null ? null : other(conductors.get(one.project)?.id, one.id);
    under.set(one.id, own ?? other(factory, one.id));
  }
  return under;
}

/**
 * The processes in the tree's order, each followed by what is under it: the factory's conductor first among the roots,
 * and under anything the conductors under it before the rest, the rest as they were listed (the newest first). What a
 * loop of `under` would leave out is put at a root, so that nothing listed is lost.
 */
export function rooted<T extends Treed>(processes: readonly T[]): Rooted<T>[] {
  const under = underOf(processes);
  const below = new Map<string | null, T[]>();
  for (const one of processes) {
    const at = under.get(one.id) ?? null;
    below.set(at, [...(below.get(at) ?? []), one]);
  }
  // Conductors first, the factory's before a project's, and otherwise as listed.
  const rank = (one: T) => (isConductor(one) ? (one.project === null ? 0 : 1) : 2);
  for (const [at, ones] of below) below.set(at, ones.map((one, n) => [one, n] as const).sort((a, b) => rank(a[0]) - rank(b[0]) || a[1] - b[1]).map(([one]) => one));
  const out: Rooted<T>[] = [];
  const seen = new Set<string>();
  const visit = (one: T, depth: number) => {
    if (seen.has(one.id)) return;
    seen.add(one.id);
    out.push({ instance: one, under: depth === 0 ? null : (under.get(one.id) ?? null), depth });
    for (const child of below.get(one.id) ?? []) visit(child, depth + 1);
  };
  for (const root of below.get(null) ?? []) visit(root, 0);
  for (const one of processes) visit(one, 0);
  return out;
}

/**
 * What was decided of a process that failed, in words; nothing of one that did not fail, nor of a child, which what
 * started it looks after. Decided `nothing` is a first run that failed where no newer process of its project stands
 * under its key in `all`, and one that a newer one stands in the place of where one does (`conducts::policy`).
 */
export function decidedSaid(one: Pick<Instance, 'id' | 'status' | 'parent' | 'key' | 'project' | 'created' | 'decided' | 'supervisor'>, all: readonly Pick<Instance, 'id' | 'key' | 'project' | 'created'>[] = []): string | null {
  if (one.status !== 'failed' || one.parent) return null;
  if (one.decided === 'told') return 'failed; told';
  if (one.decided === 'nothing') {
    const newer = all.some((other) => other.id !== one.id && other.key === one.key && other.project === one.project && other.created > one.created);
    return newer ? 'failed; a newer one stands in its place' : 'failed on its first run';
  }
  return one.supervisor ? 'failed; not decided yet' : 'failed before it was looked after';
}

/** The command that applies a failed process again, as whoever runs it, from a terminal. */
export const againCommand = (id: string): string => `mw apply --process ${id}`;

/**
 * Of what the factory's bot did lately, what it did as the conductor of `place`: of a record of that project, or said
 * in a channel of it (`channelOf` says a channel's project; nothing where it is no project's, `undefined` where the
 * reader does not know the channel). The factory's conductor did what is of no project.
 */
export function doneBy(lines: readonly Done[], place: string, channelOf: (channel: string) => string | null | undefined): Done[] {
  const project = place === FACTORY ? null : place;
  return lines.filter((line) => {
    if (line.kind === 'record') return (line.project ?? null) === project || (project === null && line.project === FACTORY);
    if (!line.channel) return false;
    const of = channelOf(line.channel);
    return of !== undefined && (of ?? null) === project;
  });
}

/** The topics of what the conductors do and what a person does to a process's labels, as Activity's Log says them. */
export const CONDUCTED = ['process.adopted', 'process.told', 'process.unsaid', 'process.let_be', 'process.taken_over', 'instance.labelled'];

const listed = (words: unknown): string[] => (Array.isArray(words) ? words.filter((one): one is string => typeof one === 'string') : []);

/**
 * One of `CONDUCTED` as a line of the Log: what happened, and the rest with each process by its id, which the Log says
 * by name. `conductor` says what the conductor of a place is called; `who` who did what was not a conductor's doing.
 */
export function conductedLine(event: Pick<FleetEvent, 'topic' | 'data' | 'source'>, conductor: (place: string) => string, who: (actor: string) => string = (actor) => actor): Line | null {
  const data = (event.data ?? {}) as Record<string, unknown>;
  const text = (key: string) => (typeof data[key] === 'string' ? (data[key] as string) : '');
  const by = conductor(text('project') || FACTORY);
  const process = text('process') || event.source?.instance || '';
  switch (event.topic) {
    case 'process.adopted':
      return { what: 'Looked after', more: `${by} looks after ${process} from now.` };
    case 'process.told':
      return { what: 'A failure told', more: `${process} failed, and ${by} told its project's channel and whoever applied it.` };
    case 'process.unsaid':
      return { what: "A failure's word owed", more: `${process} failed, and ${by} could not say so in its project's channel, so it is owed: ${text('why').replace(/\.$/, '') || 'it is no member there'}.` };
    case 'process.let_be':
      return { what: 'A failure let be', more: `${process} failed, and ${by} did nothing more: it never stood, or a newer one stands in its place.` };
    case 'process.taken_over':
      return { what: 'Taken over', more: `${by} looks after ${process} from now${text('was') ? `, in the place of ${text('was')}` : ''}.` };
    case 'instance.labelled': {
      const added = listed(data.added);
      const removed = listed(data.removed);
      const said = [added.length > 0 && `added ${added.join(', ')}`, removed.length > 0 && `removed ${removed.join(', ')}`].filter(Boolean).join('; ') || 'its labels unchanged';
      const actor = event.source?.actor;
      return { what: 'Labelled', more: `${process}: ${said}${actor ? `, by ${who(actor)}` : ''}.` };
    }
    default:
      return null;
  }
}
