// A page's blocks of code, run by the daemon behind the wall (`ran`), as
// the page has them: whether running blocks is on and with which runners,
// read once the stream is up and again as a package comes or goes; and the
// last run of each block of a page, read once a page shows its blocks and
// again as a run of it is said (`code.ran`). Off, there is nothing: no Run,
// no command, nothing read but whether it is on.
//
// On and off is a package being installed (the one that says runners),
// found by what it brings, never by its name: Settings turns it on by
// installing the one that came with the program.

import { signal } from '@preact/signals';
import { ApiError, call } from './api.ts';
import { gathered, OWN } from './gathered.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { me } from './store.ts';
import type { BlockRun, CodeStatus, HiddenTests, RunAnswer } from './coderunsaid.ts';

export { endedSaid, languageOf, runnerOf, testsOf, testsSaid } from './coderunsaid.ts';
export type { BlockRun, CodeRunner, CodeStatus, HiddenTests, Outcome, RunAnswer, Tested } from './coderunsaid.ts';

/** Whether running blocks is on, and its runners: nothing while it is off. */
export const codeOn = signal<CodeStatus | null>(null);

let reading: Promise<void> | null = null;
/** Reads whether running blocks is on: it is off where the daemon says no route of it answers. */
export function readCode(): Promise<void> {
  if (reading) return reading;
  reading = (async () => {
    if (!me.value) return;
    try {
      const status = await gathered<CodeStatus | { off: string }>('/code', OWN);
      codeOn.value = 'off' in status ? null : status;
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) codeOn.value = null;
    }
  })().finally(() => (reading = null));
  return reading;
}

/** The last run of each block of each page read, by page. */
export const pageRuns = signal<Record<string, BlockRun[]>>({});
const asked = new Set<string>();

/** Reads the runs of `page`, once it shows its blocks; again whenever asked after a run of it was said. */
export async function readRuns(page: string, again = false): Promise<void> {
  if (!codeOn.peek() || (asked.has(page) && !again)) return;
  asked.add(page);
  try {
    const read = await call<{ runs: BlockRun[] }>('GET', `/code/runs?page=${encodeURIComponent(page)}`);
    pageRuns.value = { ...pageRuns.peek(), [page]: read.runs };
  } catch {
    asked.delete(page);
  }
}

/** Runs a block of `page` as it is written now, with the hidden tests its fence names now; `allow` says what was answered yes to of what is asked once. */
export function runBlock(page: string, block: number, language: string, code: string, allow: string[] = [], tests: string | null = null): Promise<RunAnswer> {
  return call<RunAnswer>('POST', '/code/run', { page, block, language, code, allow, ...(tests ? { tests } : {}) });
}

/**
 * Whether whoever is signed in may change `page`, and so read its blocks' hidden tests: a topic's as records are
 * written, a document's as a project's files are. Nobody else asks for them, and the daemon would refuse them.
 */
export function mayReadTests(page: string): boolean {
  const scopes = me.value?.principal.scopes ?? [];
  return covers(scopes, page.startsWith('topic:') ? 'records:write' : 'projects:write');
}

/** The hidden tests of each page read, by page and then by name: read only by whoever may change the page. */
export const pageTests = signal<Record<string, Record<string, HiddenTests>>>({});
const testsAsked = new Set<string>();

/** Reads the hidden tests of `page`, where whoever is signed in may change it; again whenever they are said changed. */
export async function readTests(page: string, again = false): Promise<void> {
  if (!codeOn.peek() || !mayReadTests(page) || (testsAsked.has(page) && !again)) return;
  testsAsked.add(page);
  try {
    const read = await call<{ tests: HiddenTests[] }>('GET', `/code/tests?page=${encodeURIComponent(page)}`);
    pageTests.value = { ...pageTests.peek(), [page]: Object.fromEntries(read.tests.map((one) => [one.name, one])) };
  } catch {
    testsAsked.delete(page);
  }
}

/** Keeps the hidden tests called `name` of `page` (empty takes them away), then reads them again. */
export async function keepTests(page: string, name: string, tests: string): Promise<void> {
  await call('PUT', '/code/tests', { page, name, tests });
  await readTests(page, true);
}

/** Keeps a run that was answered, at once: the page shows it before what is said of it comes back. */
export function keepRun(run: BlockRun): void {
  const runs = (pageRuns.peek()[run.page] ?? []).filter((one) => one.block !== run.block);
  pageRuns.value = { ...pageRuns.peek(), [run.page]: [...runs, run].sort((a, b) => a.block - b.block) };
}

/** Turns running blocks on or off for the factory: the package that says runners installed, or removed. */
export async function turnCode(on: boolean): Promise<void> {
  const packages = await call<{ packages: { name: string; runners: unknown }[]; offered: { name: string; runners: unknown }[] }>('GET', '/packages');
  const brings = (list: { name: string; runners: unknown }[]) => list.find((one) => one.runners !== null && one.runners !== undefined)?.name;
  const installed = brings(packages.packages);
  if (on && !installed) {
    const offered = brings(packages.offered);
    if (!offered) throw new Error('No package that runs blocks of code came with this program.');
    await call('POST', '/packages', { name: offered });
  }
  if (!on && installed) await call('DELETE', `/packages/${encodeURIComponent(installed)}`);
  await readCode();
}

stream.on(['package.added', 'package.removed'], () => {
  asked.clear();
  testsAsked.clear();
  void readCode().then(() => {
    if (!codeOn.peek()) pageRuns.value = {};
  });
});
stream.on('code.ran', (event) => {
  const page = (event.data as { page?: string }).page;
  if (page && asked.has(page)) void readRuns(page, true);
});
stream.on('code.allowed', () => void readCode());
stream.on('code.tests', (event) => {
  const page = (event.data as { page?: string }).page;
  if (page && testsAsked.has(page)) void readTests(page, true);
});
stream.onStatus((up) => {
  if (up && me.value) void readCode();
});
