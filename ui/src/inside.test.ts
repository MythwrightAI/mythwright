import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Listed } from './blueprintlist.ts';
import type { Branch } from './gitpage.ts';
import { blueprintHeld, branchesHeld, environmentHeld, pipelineHeld, standsSaid } from './inside.ts';
import type { Environment } from './projectenvs.ts';

const ago = (at: number) => `${at} ago`;
const env = (more: Partial<Environment>): Environment => ({ name: 'staging', vars: {}, made: 1, by_name: 'Ada', ...more });
const ran = { branch: 'main', commit: 'abcdef0123', blueprint: 'deploy', at: 5, by_name: 'Ada', instance: 'i1', run: 'r1' };

test('an environment says how what was last loaded into it went, with the page’s whole sentence as its title', () => {
  const loaded = (status?: 'running' | 'ok' | 'failed' | 'cancelled') =>
    environmentHeld(env({ ran: { ...ran, status }, last: { kind: 'loaded', said: 'main at abcdef0, went well, by Ada', at: 5, run: 'r1' } }), ago);
  assert.deepEqual(loaded('ok'), { key: 'staging', label: 'staging', says: 'deployed', tone: 'ok', title: 'main at abcdef0, went well, by Ada, 5 ago' });
  assert.deepEqual([loaded('running').says, loaded('running').tone], ['deploying', 'busy']);
  assert.deepEqual([loaded('failed').says, loaded('failed').tone], ['failing', 'bad']);
  // Its run no longer kept, how it went is not known: it was loaded, and no more is said.
  assert.deepEqual([loaded(undefined).says, loaded(undefined).tone], ['loaded', 'quiet']);
});

test('an environment something was applied under says how its latest run went', () => {
  const applied = (status: string) =>
    environmentHeld(env({ last: { kind: 'applied', said: 'std/board, failed, by Ada', at: 9, run: 'r2' }, runs: [{ run: 'r2', status, at: 9, what: 'std/board', by_name: 'Ada' }] }), ago);
  assert.deepEqual([applied('ok').says, applied('ok').tone], ['ran', 'ok']);
  assert.deepEqual([applied('running').says, applied('running').tone], ['running', 'busy']);
  assert.deepEqual([applied('failed').says, applied('failed').tone], ['failing', 'bad']);
});

test('an environment with something running and no run read says it runs, and one where nothing ran says so', () => {
  assert.equal(environmentHeld(env({ last: { kind: 'running', said: '1 running under it, with no run yet' } }), ago).says, 'running');
  const never = environmentHeld(env({ last: { kind: 'unsaid', said: 'nothing has run under it' } }), ago);
  assert.deepEqual([never.says, never.tone, never.title], ['not run', 'quiet', 'nothing has run under it']);
  assert.equal(environmentHeld(env({}), ago).says, 'not run');
});

test('a blueprint says whether it runs and as how many processes, as its row says', () => {
  const listed = (live: number, instances = 1): Listed => ({ name: 'std/board', version: '1', written: 'rust', from: 'program', meta: null, live, instances: Array(instances).fill({}), runs: [] });
  assert.deepEqual(blueprintHeld(listed(1)), { key: 'std/board', label: 'std/board', says: 'running', tone: 'ok', title: 'std/board: Running' });
  assert.deepEqual([blueprintHeld(listed(3, 3)).says, blueprintHeld(listed(3, 3)).title], ['running on 3', 'std/board: Running as 3 processes']);
  assert.deepEqual([blueprintHeld(listed(0, 2)).says, blueprintHeld(listed(0, 2)).tone, blueprintHeld(listed(0, 2)).title], ['not running', 'quiet', 'std/board: Not running (2 ended)']);
});

test('the branch the folder is on comes first, with how it stands against what it follows; a remote’s are left to the Git page', () => {
  const branch = (name: string, remote?: string): Branch => ({ name, ...(remote ? { remote } : {}), refname: remote ? `refs/remotes/${remote}/${name}` : `refs/heads/${name}`, commit: 'c', at: 1, subject: `on ${name}` });
  const all = [branch('alpha'), branch('main'), branch('main', 'origin'), branch('zeta')];
  const head = { branch: 'main', commit: 'c', upstream: 'origin/main', ahead: 2, behind: 1 };
  const held = branchesHeld(all, head);
  assert.deepEqual(
    held.map((one) => [one.label, one.says, one.refname]),
    [
      ['main', 'here ↑2 ↓1', 'refs/heads/main'],
      ['alpha', '', 'refs/heads/alpha'],
      ['zeta', '', 'refs/heads/zeta'],
    ],
  );
  assert.equal(held[0]!.title, 'Where the folder is, following origin/main: on main');
  assert.equal(branchesHeld(all, { branch: 'main', commit: 'c' })[0]!.says, 'here', 'following nothing, nothing is said of how it stands');
  assert.equal(standsSaid({ branch: 'main', upstream: 'origin/main', ahead: 0, behind: 0 }), '', 'level with it');
  assert.deepEqual(branchesHeld([], { branch: 'main', commit: null }), [], 'nothing committed is no branch');
});

test('a pipeline says how its newest run went, by its row’s first mark, or that it never ran', () => {
  const mark = (status: string, started: number) => ({ run: `r${started}`, status, started });
  assert.deepEqual(pipelineHeld('check', [mark('ok', 9), mark('failed', 3)], ago), { key: 'check', label: 'check', says: 'succeeded', tone: 'ok', title: 'check: its last run succeeded, 9 ago' });
  assert.deepEqual([pipelineHeld('check', [mark('failed', 9)], ago).says, pipelineHeld('check', [mark('failed', 9)], ago).tone], ['failed', 'bad']);
  assert.deepEqual([pipelineHeld('check', [mark('running', 9)], ago).says, pipelineHeld('check', [mark('running', 9)], ago).title], ['running', 'check: its last run is running, 9 ago']);
  assert.deepEqual([pipelineHeld('check', [], ago).says, pipelineHeld('check', [], ago).tone], ['never run', 'quiet']);
  // Its runs not read yet, nothing is said of them.
  assert.equal(pipelineHeld('check', undefined, ago).says, '');
  // One from before blueprints is called what its row calls it, and known by its whole name.
  const before = pipelineHeld('pipelines/deploy', [], ago);
  assert.deepEqual([before.key, before.label], ['pipelines/deploy', 'deploy']);
});
