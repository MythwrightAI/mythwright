// The work of one project stopped for a while and started again (decision
// 0048, `/api/work`): how it stands, what a stop would cut, and the
// confirmation's two choices, each said in a sentence.

import { call } from './api.ts';

/** Which of the confirmation's two choices was made. */
export type How = 'terminate' | 'safe';

/** How a project's work is stopped, as the daemon says it with the project. */
export interface WorkStopped {
  stands: 'holding' | 'held';
  how?: How;
  since: number;
  by: string;
  by_name: string;
  /** What the key it was pressed through is called, where an application's was. */
  through?: string;
  /** Until when, where it was said. */
  until?: number;
}

/** What is at work for a project now: cut by terminate, and finished first whichever is chosen. */
export interface AtWork {
  cut: string[];
  finishes: string[];
}

/** How one project's work stands (`GET /api/work?project=`). */
export interface Standing {
  project: string;
  state: 'on' | 'stopping' | 'stopped' | 'starting';
  stopped: WorkStopped | null;
  at_work: AtWork;
  said?: string;
}

export const standing = (project: string) => call<Standing>('GET', `/work?project=${encodeURIComponent(project)}`);
export const stopWork = (project: string, how: How) => call<Standing>('POST', '/work', { project, to: 'stopped', how });
export const startWork = (project: string) => call<Standing>('POST', '/work', { project, to: 'on' });

/** Whether a stop is to be asked about first: only where something is at work. */
export const asksFirst = (now: AtWork): boolean => now.cut.length > 0 || now.finishes.length > 0;

/** The confirmation's question and what it says is at work, for `name`. */
export function askedSaid(name: string, now: AtWork): { title: string; lines: string[] } {
  const lines: string[] = [];
  if (now.cut.length > 0) lines.push(`At work now: ${now.cut.join(', ')}.`);
  if (now.finishes.length > 0) lines.push(`Not cut half way, and finished first: ${now.finishes.join(', ')}.`);
  return { title: `Stop the work of ${name}?`, lines };
}

/** What is said of a project whose work is stopped, wherever its work is shown: `at` is how a time is written. */
export function stoppedSaid(stopped: WorkStopped, at: (ms: number) => string): string {
  const by = `by ${stopped.by_name}${stopped.through ? ` through ${stopped.through}` : ''}`;
  if (stopped.stands === 'holding') return `Its work is being stopped${stopped.how === 'safe' ? ', what is at work finishing' : ''}, ${by}`;
  return `Its work is stopped${stopped.until ? ` until ${at(stopped.until)}` : ''}, ${by}`;
}
