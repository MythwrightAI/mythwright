import assert from 'node:assert/strict';
import { test } from 'node:test';
import { usedBy, usedHere } from './extused.ts';

const installed = [
  { name: 'claude', title: 'Claude Code', agent: true, blueprints: [] },
  { name: 'github', title: 'GitHub', agent: false, blueprints: ['github/issues', 'github/pull-requests'] },
  { name: 'quiz', title: 'Quiz', agent: false, blueprints: ['quiz/page'] },
  { name: 'kimi', title: 'Kimi Code', agent: true },
];
const here = new Set(['shop', 'docs']);

test('an extension is used here where an agent of one of the workspace projects runs on it', () => {
  const agents = [
    { name: 'shop-worker-1', adapter: 'claude', project: 'shop' },
    { name: 'shop-worker-2', adapter: 'claude', project: 'shop' },
    { name: 'far-worker', adapter: 'kimi', project: 'elsewhere' },
    { name: 'loose', adapter: 'kimi', project: null },
  ];
  const { used, unused } = usedHere(installed, agents, [], here);
  assert.deepEqual(used.map((one) => [one.extension.name, one.agents]), [['claude', ['shop-worker-1', 'shop-worker-2']]]);
  assert.deepEqual(unused.map((one) => one.name), ['github', 'quiz', 'kimi']);
});

test('an extension is used here where one of its blueprints runs in one of the workspace projects, each named once', () => {
  const running = [
    { blueprint: 'github/issues', project: 'shop' },
    { blueprint: 'github/issues', project: 'docs' },
    { blueprint: 'quiz/page', project: 'elsewhere' },
    { blueprint: 'std/council', project: 'shop' },
  ];
  const { used, unused } = usedHere(installed, [], running, here);
  assert.deepEqual(used.map((one) => [one.extension.name, one.blueprints]), [['github', ['github/issues']]]);
  assert.deepEqual(unused.map((one) => one.name), ['claude', 'quiz', 'kimi']);
});

test('a blueprint of a daemon that lists none is still known by its extension name before the slash', () => {
  const { used } = usedHere([{ name: 'kimi', title: 'Kimi Code', agent: true }], [], [{ blueprint: 'kimi/setup', project: 'shop' }], here);
  assert.deepEqual(used.map((one) => one.blueprints), [['kimi/setup']]);
});

test('what a used one is used by is said in a few words', () => {
  const one = (agents: string[], blueprints: string[]) => usedBy({ extension: installed[0]!, agents, blueprints });
  assert.equal(one(['shop-worker-1'], []), 'shop-worker-1');
  assert.equal(one(['a', 'b', 'c'], []), '3 agents');
  assert.equal(one(['a', 'b'], ['quiz/page']), '2 agents, quiz/page');
  assert.equal(one([], ['github/issues']), 'github/issues');
});
