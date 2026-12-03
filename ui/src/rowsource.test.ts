import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fromSaid, heardOf, lastRan } from './rowsource.ts';
import type { Ran } from './rowsource.ts';

const named = (actor: string) => ({ 'key:cred_1': 'the key ci', 'user:ada': 'Ada' })[actor] ?? null;
const runs: Ran[] = [
  { id: 'r3', flow: 'on.built', status: 'ok', started: 300, event: { ts: 290, topic: 'build.ran', source: { actor: 'key:cred_1' } } },
  { id: 'r2', flow: 'on.built', status: 'ok', started: 200, event: { ts: 190, topic: 'build.ran', source: { actor: 'user:ada' } } },
  { id: 'r1', flow: 'main', status: 'ok', started: 100 },
];

test('who said an event is said by what is known of them, and nothing is guessed', () => {
  for (const [source, words] of [
    [{ actor: 'key:cred_1' }, 'by something outside the factory (the key ci)'],
    [{ actor: 'key:gone' }, 'by something outside the factory'],
    [{ actor: 'caller:ci' }, 'by something outside the factory'],
    [{ actor: 'user:ada' }, 'by Ada'],
    [{ actor: 'user:gone' }, ''],
    [{ actor: 'user:ada', run: 'r9' }, 'by a blueprint'],
    [{ actor: 'system' }, 'by the factory'],
    [null, ''],
  ] as const)
    assert.equal(fromSaid(source, named), words, JSON.stringify(source));
});

test('what a blueprint is begun for says when it last came, where a run at hand says', () => {
  const meta = { name: 'insights', version: '1', hears: [{ name: 'built', on: 'build.ran' }, { name: 'deployed', on: 'deploy.ran' }, { name: 'daily', at: '09:00 UTC' }, { name: 'often', every: '10m' }] };
  assert.deepEqual(heardOf(meta, runs, named), [
    { words: 'Hears build.ran', at: 290, from: 'by something outside the factory (the key ci)', run: 'r3' },
    { words: 'Hears deploy.ran', at: null, from: '', run: null },
    { words: 'Runs each day at 09:00 UTC', at: null, from: '', run: null },
    { words: 'Runs every 10m', at: null, from: '', run: null },
  ]);
  assert.deepEqual(heardOf(null, runs, named), []);
});

test('how its last run went is said', () => {
  const ago = () => '3 min ago';
  assert.deepEqual(lastRan(runs, ago), { words: 'Last ran 3 min ago, and went well', run: 'r3', grave: false });
  assert.deepEqual(lastRan([{ ...runs[0]!, status: 'failed', error: 'no table' }], ago), { words: 'Last ran 3 min ago, and failed: no table', run: 'r3', grave: true });
  assert.equal(lastRan([], ago), null);
});
