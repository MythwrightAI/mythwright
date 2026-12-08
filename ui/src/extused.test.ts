import assert from 'node:assert/strict';
import { test } from 'node:test';
import { usedBy, usedHere } from './extused.ts';

const installed = [
  { name: 'ink', title: 'Ink Agents', agent: true, blueprints: [] },
  { name: 'tracker', title: 'Tracker', agent: false, blueprints: ['tracker/issues', 'tracker/pull-requests'] },
  { name: 'quiz', title: 'Quiz', agent: false, blueprints: ['quiz/page'] },
  { name: 'quill', title: 'Quill Agents', agent: true },
];
const here = new Set(['shop', 'docs']);

test('an extension is used here where an agent of one of the workspace projects runs on it', () => {
  const agents = [
    { name: 'shop-worker-1', adapter: 'ink', project: 'shop' },
    { name: 'shop-worker-2', adapter: 'ink', project: 'shop' },
    { name: 'far-worker', adapter: 'quill', project: 'elsewhere' },
    { name: 'loose', adapter: 'quill', project: null },
  ];
  const { used, unused } = usedHere(installed, agents, [], here);
  assert.deepEqual(used.map((one) => [one.extension.name, one.agents]), [['ink', ['shop-worker-1', 'shop-worker-2']]]);
  assert.deepEqual(unused.map((one) => one.name), ['tracker', 'quiz', 'quill']);
});

test('an extension is used here where one of its blueprints runs in one of the workspace projects, each named once', () => {
  const running = [
    { blueprint: 'tracker/issues', project: 'shop' },
    { blueprint: 'tracker/issues', project: 'docs' },
    { blueprint: 'quiz/page', project: 'elsewhere' },
    { blueprint: 'std/council', project: 'shop' },
  ];
  const { used, unused } = usedHere(installed, [], running, here);
  assert.deepEqual(used.map((one) => [one.extension.name, one.blueprints]), [['tracker', ['tracker/issues']]]);
  assert.deepEqual(unused.map((one) => one.name), ['ink', 'quiz', 'quill']);
});

test('a blueprint of a daemon that lists none is still known by its extension name before the slash', () => {
  const { used } = usedHere([{ name: 'quill', title: 'Quill Agents', agent: true }], [], [{ blueprint: 'quill/setup', project: 'shop' }], here);
  assert.deepEqual(used.map((one) => one.blueprints), [['quill/setup']]);
});

test('what a used one is used by is said in a few words', () => {
  const one = (agents: string[], blueprints: string[]) => usedBy({ extension: installed[0]!, agents, blueprints });
  assert.equal(one(['shop-worker-1'], []), 'shop-worker-1');
  assert.equal(one(['a', 'b', 'c'], []), '3 agents');
  assert.equal(one(['a', 'b'], ['quiz/page']), '2 agents, quiz/page');
  assert.equal(one([], ['tracker/issues']), 'tracker/issues');
});
