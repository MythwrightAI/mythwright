// What a project's Environments, Pipelines, Blueprints and Git lines hold
// in the side panel once they are unfolded, as each line says it: an
// environment by its name and how it stands, a pipeline by its name and
// how its last run went, a blueprint by its name and whether it runs, a
// branch by its name, the one the folder is on first. Each says what its
// page says, shorter: the page's own words are the line's title.
//
// Holds nothing of the page, so that its test can read it.

import type { Listed } from './blueprintlist.ts';
import { stateOf } from './blueprintlist.ts';
import type { Ran } from './envrun.ts';
import { lastRunSaid } from './envrun.ts';
import type { Branch, Head } from './gitpage.ts';
import type { Mark } from './pipelines.ts';
import { shortName } from './pipelines.ts';
import type { Environment } from './projectenvs.ts';

/** How a line's few words at its end are coloured: as something that went well, failed, or is going on, or plainly. */
export type Tone = 'ok' | 'bad' | 'busy' | 'quiet';

/** One line under a thing: its name, the few words at its end, how they are coloured, and the whole sentence its page says. */
export interface Held {
  key: string;
  label: string;
  says: string;
  /** Nothing where what it says is no state (a branch). */
  tone?: Tone;
  title: string;
}

/** How a run went, in the word a line says it with, for something loaded from a branch and for anything else applied. */
const LOADED: Record<NonNullable<Ran['status']>, [string, Tone]> = {
  ok: ['deployed', 'ok'],
  running: ['deploying', 'busy'],
  failed: ['failing', 'bad'],
  cancelled: ['cancelled', 'quiet'],
};
const APPLIED: Record<NonNullable<Ran['status']>, [string, Tone]> = {
  ok: ['ran', 'ok'],
  running: ['running', 'busy'],
  failed: ['failing', 'bad'],
  cancelled: ['cancelled', 'quiet'],
};

/**
 * How an environment stands, as its page's *Last run* says it: what was
 * last loaded into it from a branch and how that went, else how the
 * latest run of what was applied under it went, else that something runs
 * under it, else that nothing ran.
 */
export function environmentHeld(one: Environment, ago: (at: number) => string): Held {
  const title = lastRunSaid(one.last, ago) || 'Nothing is said of what it ran';
  const of = (said: string, tone: Tone): Held => ({ key: one.name, label: one.name, says: said, tone, title });
  const last = one.last;
  if (last?.kind === 'loaded') {
    // How its run went is known only while the run is kept.
    const [said, tone] = (one.ran?.status && LOADED[one.ran.status]) || ['loaded', 'quiet'];
    return of(said, tone);
  }
  if (last?.kind === 'applied') {
    const status = one.runs?.find((run) => run.run === last.run)?.status ?? one.runs?.[0]?.status;
    const [said, tone] = (status && APPLIED[status as keyof typeof APPLIED]) || ['ran', 'quiet'];
    return of(said, tone);
  }
  if (last?.kind === 'running') return of('running', 'busy');
  return of('not run', 'quiet');
}

/** A blueprint the project runs, as its page's row says whether it runs and as how many processes. */
export function blueprintHeld(one: Listed): Held {
  const state = stateOf(one);
  const says = !state.running ? 'not running' : one.live === 1 ? 'running' : `running on ${one.live}`;
  return { key: one.name, label: one.name, says, tone: state.running ? 'ok' : 'quiet', title: `${one.name}: ${state.says}` };
}

/** How the branch the folder is on stands against the one it follows, shortly: nothing where it follows none or is level with it. */
export function standsSaid(head: Head | undefined): string {
  if (!head?.upstream) return '';
  const [ahead, behind] = [head.ahead ?? 0, head.behind ?? 0];
  return [ahead > 0 ? `↑${ahead}` : '', behind > 0 ? `↓${behind}` : ''].filter(Boolean).join(' ');
}

/**
 * A repository's own branches as lines: the one its folder is on first,
 * saying how it stands against the branch it follows where that is known,
 * then the rest as git lists them. A remote's are on the Git page.
 */
export function branchesHeld(branches: Branch[], head: Head | undefined): (Held & { refname: string })[] {
  const own = branches.filter((one) => one.remote === undefined);
  const current = head?.branch ?? null;
  const first = [...own.filter((one) => one.name === current), ...own.filter((one) => one.name !== current)];
  return first.map((one) => {
    const here = one.name === current;
    const stands = here ? standsSaid(head) : '';
    return {
      key: one.refname,
      refname: one.refname,
      label: one.name,
      says: here ? (stands ? `here ${stands}` : 'here') : '',
      title: here ? `Where the folder is${head?.upstream ? `, following ${head.upstream}` : ''}: ${one.subject}` : one.subject,
    };
  });
}

/** How a pipeline's last run went, in the word its line says it with. */
const RAN: Record<string, [string, Tone]> = {
  ok: ['succeeded', 'ok'],
  running: ['running', 'busy'],
  failed: ['failed', 'bad'],
  cancelled: ['cancelled', 'quiet'],
};

/**
 * A pipeline of the project, by its name as its row on the Pipelines page
 * says it, with how its newest run went (the first of that row's marks),
 * or that it never ran; `marks` nothing while its runs are not read.
 */
export function pipelineHeld(name: string, marks: Mark[] | undefined, ago: (at: number) => string): Held {
  const label = shortName(name);
  const last = marks?.[0];
  if (!marks) return { key: name, label, says: '', title: name };
  if (!last) return { key: name, label, says: 'never run', tone: 'quiet', title: `${label}: never run` };
  const [said, tone] = RAN[last.status] ?? [last.status, 'quiet'];
  return { key: name, label, says: said, tone, title: `${label}: its last run ${said === 'running' ? 'is running' : said}, ${ago(last.started)}` };
}
