// The blueprints a project runs, as its Blueprints page lists them
// (`views/blueprints.tsx`): one row each, by its name, with its version,
// what it is written in, its settings and its latest run, and each opened
// in the drawer for what it says of itself, its instances and its runs.
//
// What is listed is the daemon's to say (`GET /api/projects/{id}/blueprints`):
// a blueprint is listed where an instance of it is the project's. What is
// here is functions of that answer, with nothing of the page in them, so
// that their tests can read them.

import type { Fields } from './api.ts';
import type { Run } from './gave.ts';
import type { Meta, Setting } from './behaving.ts';
import { covers } from './holds.ts';
import type { Uses } from './uses.ts';

/** One of the instances of a blueprint in the project, as the list hands it. */
export interface Ran {
  id: string;
  key: string;
  status: 'starting' | 'active' | 'done' | 'failed' | 'stopped';
  params: Fields;
  updated: number;
}

/** A blueprint the project runs, as the daemon lists it. */
export interface Listed {
  name: string;
  /** What its newest instance runs. */
  version: string | null;
  written: 'rust' | 'javascript' | 'typescript' | 'webassembly';
  from: 'program' | 'package' | 'factory' | 'project';
  /** What new work in the project runs under the name now: the project's own where it has one, else as it ships. */
  finds?: { version: string; from: Listed['from'] } | null;
  /** What it says of itself, its settings among it; none where it is not found any more. */
  meta: Meta | null;
  /** How many of its instances are running. */
  live: number;
  /** Its instances in the project, those running first, the newest of each first. */
  instances: Ran[];
  /** Its latest runs, the newest first. */
  runs: Run[];
}

/** Whether whoever is signed in may read what runs, and so has a project's Blueprints page. */
export function readsRuns(scopes: string[]): boolean {
  return covers(scopes, 'blueprints:read');
}

/**
 * Whether a project has a Blueprints line in the side panel: for whoever
 * may read what runs, where something runs in it (`applied` of what the
 * daemon says it uses: what has an instance alive there). A project that
 * runs nothing lists nothing under it for it, as a page with nothing under
 * it has no arrow.
 */
export function listsRuns(scopes: string[], uses: Pick<Uses, 'applied'> | undefined): boolean {
  return readsRuns(scopes) && (uses?.applied.length ?? 0) > 0;
}

const WRITTEN: Record<Listed['written'], string> = { rust: 'Rust', javascript: 'JavaScript', typescript: 'TypeScript', webassembly: 'WebAssembly' };

/** What it is written in, as people say it. */
export function writtenIn(one: Pick<Listed, 'written'>): string {
  return WRITTEN[one.written] ?? one.written;
}

const FROM: Record<Listed['from'], string> = {
  program: 'Comes with the program',
  package: 'Comes with an installed package',
  factory: 'Loaded into this factory',
  project: "This resource group's own",
};

/** Where it comes from, in a few words. */
export function fromSaid(one: Pick<Listed, 'from'>): string {
  return FROM[one.from] ?? '';
}

const WHOSE: Record<Listed['from'], string> = {
  program: 'the one that comes with the program',
  package: 'the one its package brings',
  factory: "the factory's own",
  project: "this resource group's own",
};

/**
 * What new work here runs, where that is not what runs now: a project's
 * own loaded since, or the one that ships once the project's own is
 * removed, which what stands takes once applied again. Nothing where the
 * two are the same.
 */
export function newWorkSaid(one: Pick<Listed, 'version' | 'from' | 'finds'>): string | null {
  const finds = one.finds;
  if (!finds || (finds.version === one.version && finds.from === one.from)) return null;
  return `New work here runs ${WHOSE[finds.from] ?? finds.from}, version ${finds.version}.`;
}

/** One of its settings as it stands in the project: what it is set to, or that its instances differ. */
export interface SettingNow {
  name: string;
  kind: string;
  sentence: string;
  /** What it is, in words: as set, else its default, else that nothing is said. */
  value: string;
  /** Whether that is its default, nothing having been said. */
  usual: boolean;
  /** Its instances are set to different values: how many there are. */
  differs?: number;
}

const word = (value: unknown): string => (typeof value === 'string' ? value : JSON.stringify(value));

/**
 * Each setting it takes, as its instances in the project have it: those
 * running, or the newest where none is. A setting none of them was given,
 * or each was given as its default, is as usual; one they were given
 * differently says how many ways.
 */
export function settingsOf(one: Listed): SettingNow[] {
  const running = one.instances.filter((ran) => ran.status === 'starting' || ran.status === 'active');
  // Where none runs, the newest that ended is what it was last set to: one applied again since is that one.
  const newest = [...one.instances].sort((a, b) => b.updated - a.updated).slice(0, 1);
  const looked = running.length > 0 ? running : newest;
  return (one.meta?.takes ?? []).map((setting: Setting) => {
    const given = looked.filter((ran) => Object.hasOwn(ran.params ?? {}, setting.name)).map((ran) => word(ran.params[setting.name]));
    const ways = [...new Set(given)];
    const base = { name: setting.name, kind: setting.kind, sentence: setting.sentence ?? '' };
    if (ways.length > 1) return { ...base, value: `${ways.length} values`, usual: false, differs: ways.length };
    const usual = setting.default === undefined || setting.default === null ? 'not said' : setting.default === '' ? 'empty' : word(setting.default);
    // The daemon hands an instance its settings with each default filled in: one set to its default is as usual.
    const isUsual = setting.default !== undefined && setting.default !== null && ways[0] === word(setting.default);
    if (ways.length === 1 && given.length === looked.length) return isUsual ? { ...base, value: usual, usual: true } : { ...base, value: ways[0]!, usual: false };
    if (ways.length === 1) return { ...base, value: `${ways[0]} on some, ${usual} on the rest`, usual: false, differs: 2 };
    return { ...base, value: usual, usual: true };
  });
}

/** How many set settings its row names before it counts the rest. */
export const NAMED_IN_ROW = 4;
/** How long a value is in its row before it is cut. */
export const BRIEF_LONGEST = 40;

/**
 * A value as its row says it, short: a list by how many it holds, a record
 * by its one field or how many it has, a text by its first line and as much
 * of that as fits. All of it is in the drawer; the row only says what it is.
 */
export function brief(value: string): string {
  const read = (() => {
    if (!/^[[{]/.test(value.trim())) return undefined;
    try {
      return JSON.parse(value) as unknown;
    } catch {
      return undefined;
    }
  })();
  if (Array.isArray(read)) {
    if (read.length === 0) return 'none';
    const rows = read.every((one) => one !== null && typeof one === 'object');
    return `${read.length} ${rows ? (read.length === 1 ? 'row' : 'rows') : read.length === 1 ? 'value' : 'values'}`;
  }
  if (read !== null && typeof read === 'object') {
    const fields = Object.entries(read as Record<string, unknown>);
    if (fields.length === 0) return 'none';
    if (fields.length === 1 && typeof fields[0]![1] !== 'object') return brief(`${fields[0]![0]} ${String(fields[0]![1])}`);
    return `${fields.length} fields`;
  }
  const lines = value.split('\n');
  const first = lines[0]!.trim();
  const more = lines.length > 1 && lines.slice(1).some((line) => line.trim() !== '');
  if (first.length <= BRIEF_LONGEST) return more ? `${first} …` : first;
  // Cut at the last space that leaves most of it, so a word is not cut in two where it need not be.
  const cut = first.slice(0, BRIEF_LONGEST);
  const space = cut.lastIndexOf(' ');
  return `${(space > BRIEF_LONGEST / 2 ? cut.slice(0, space) : cut).trimEnd()} …`;
}

/**
 * Its settings in a line, for its row: the first few set ones as `name:
 * value`, each value short (`brief`), then how many more are set and how
 * many are as usual. What each is in full is in the drawer.
 */
export function settingsLine(one: Listed): string {
  const all = settingsOf(one);
  if (all.length === 0) return 'None';
  const set = all.filter((one) => !one.usual);
  const named = set.slice(0, NAMED_IN_ROW).map((one) => `${one.name}: ${brief(one.value)}`);
  const unnamed = set.length - named.length;
  const usual = all.length - set.length;
  const rest = [
    ...(unnamed === 0 ? [] : [`${unnamed} more set`]),
    ...(usual === 0 ? [] : [set.length === 0 ? (usual === 1 ? '1 setting, as usual' : `${usual} settings, as usual`) : `${usual} more as usual`]),
  ];
  return [...named, ...rest].join(', ');
}

/** Whether it runs now, and on how many instances. */
export function stateOf(one: Pick<Listed, 'live' | 'instances'>): { running: boolean; says: string } {
  if (one.live === 0) return { running: false, says: one.instances.length === 1 ? 'Not running' : `Not running (${one.instances.length} ended)` };
  return { running: true, says: one.live === 1 ? 'Running' : `Running as ${one.live} processes` };
}

/** Its newest run, where it has had any. */
export function latestRun(one: Pick<Listed, 'runs'>): Run | null {
  return one.runs.reduce<Run | null>((last, run) => (!last || run.started > last.started ? run : last), null);
}

const STATUS: Record<Run['status'], string> = { running: 'Running', ok: 'Succeeded', failed: 'Failed', cancelled: 'Cancelled' };

/** How a run went, in a word. */
export function runSaid(run: Pick<Run, 'status'>): string {
  return STATUS[run.status] ?? run.status;
}

/** The list in the order it is drawn: by name, as the daemon hands it. */
export function ordered(all: Listed[]): Listed[] {
  return [...all].sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
}
