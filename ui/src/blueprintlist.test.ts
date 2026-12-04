import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brief, fromSaid, latestRun, listsRuns, newWorkSaid, ordered, readsRuns, runSaid, settingsLine, settingsOf, stateOf, writtenIn } from './blueprintlist.ts';
import type { Listed, Ran } from './blueprintlist.ts';
import type { Run } from './gave.ts';

const ran = (id: string, status: Ran['status'], params: Ran['params'] = {}): Ran => ({ id, key: id, status, params, updated: 1 });
const run = (id: string, started: number, status: Run['status'] = 'ok'): Run => ({ id, instance: 'i1', flow: 'main', revision: 'r', status, event: null, outputs: null, error: null, started, finished: started + 5 });

const greeter: Listed = {
  name: 'greeter',
  version: '3',
  written: 'javascript',
  from: 'factory',
  meta: {
    name: 'greeter',
    version: '3',
    takes: [
      { name: 'greeting', kind: 'text', default: 'hello', sentence: 'what it says' },
      { name: 'times', kind: 'number', default: 1 },
      { name: 'who', kind: 'text' },
    ],
  },
  live: 1,
  instances: [ran('i1', 'active', { greeting: 'hi' }), ran('i0', 'done', { greeting: 'yo', times: 4 })],
  runs: [run('r1', 20), run('r2', 30, 'failed')],
};

test('what a blueprint is written in and where it comes from are said as people say them', () => {
  assert.deepEqual(['rust', 'javascript', 'typescript', 'webassembly'].map((written) => writtenIn({ written } as Listed)), ['Rust', 'JavaScript', 'TypeScript', 'WebAssembly']);
  assert.equal(fromSaid({ from: 'program' }), 'Comes with the program');
  assert.equal(fromSaid({ from: 'package' }), 'Comes with an installed package');
  assert.equal(fromSaid({ from: 'factory' }), 'Loaded into this factory');
  assert.equal(fromSaid({ from: 'project' }), "This resource group's own");
});

test('a setting is what its running instances were given, else its default, else that nothing is said', () => {
  assert.deepEqual(
    settingsOf(greeter).map((one) => [one.name, one.value, one.usual]),
    [
      ['greeting', 'hi', false],
      ['times', '1', true],
      ['who', 'not said', true],
    ],
    'the ended instance is not looked at while one runs',
  );
  assert.equal(settingsOf(greeter)[0]!.sentence, 'what it says');
  // A setting each was given as its default, as the daemon fills it in, is as usual.
  const filled = { ...greeter, instances: [ran('i1', 'active', { greeting: 'hi', times: 1 })] };
  assert.deepEqual(settingsOf(filled).map((one) => [one.name, one.value, one.usual]).slice(0, 2), [['greeting', 'hi', false], ['times', '1', true]]);
});

test('instances given a setting differently say how many ways, and some given it say what the rest are', () => {
  const two = { ...greeter, live: 2, instances: [ran('a', 'active', { greeting: 'hi' }), ran('b', 'active', { greeting: 'yo' })] };
  assert.deepEqual(settingsOf(two)[0], { name: 'greeting', kind: 'text', sentence: 'what it says', value: '2 values', usual: false, differs: 2 });
  const some = { ...greeter, live: 2, instances: [ran('a', 'active', { greeting: 'hi' }), ran('b', 'active')] };
  assert.equal(settingsOf(some)[0]!.value, 'hi on some, hello on the rest');
  // With none running, every instance is looked at.
  const ended = { ...greeter, live: 0, instances: [ran('a', 'done', { greeting: 'hi' })] };
  assert.equal(settingsOf(ended)[0]!.value, 'hi');
  // Applied again once it had ended, the newest is what it is set to now, and the one before says nothing of it.
  const again = { ...greeter, live: 0, instances: [{ ...ran('b', 'done', { greeting: 'yo' }), updated: 9 }, { ...ran('a', 'done', { greeting: 'hi' }), updated: 2 }] };
  assert.equal(settingsOf(again)[0]!.value, 'yo');
});

test("its row's settings line names each one set and counts those left as usual", () => {
  assert.equal(settingsLine(greeter), 'greeting: hi, 2 more as usual');
  assert.equal(settingsLine({ ...greeter, instances: [ran('a', 'active')] }), '3 settings, as usual');
  assert.equal(settingsLine({ ...greeter, meta: { name: 'x', version: '1', takes: [{ name: 'a', kind: 'text' }] }, instances: [ran('a', 'active')] }), '1 setting, as usual');
  assert.equal(settingsLine({ ...greeter, meta: { name: 'x', version: '1' } }), 'None');
  assert.equal(settingsLine({ ...greeter, meta: null }), 'None', 'one not found any more says nothing of itself');
});

test('a value in its row is said short: a list by its count, a record by its field, a text by its first line', () => {
  for (const [value, said] of [
    ['shop', 'shop'],
    ['[{"a":1},{"a":2},{"a":3}]', '3 rows'],
    ['[{"a":1}]', '1 row'],
    ['["x","y"]', '2 values'],
    ['[]', 'none'],
    ['{"stage":"work"}', 'stage work'],
    ['{"a":1,"b":2}', '2 fields'],
    ['{}', 'none'],
    ['first line\nsecond line', 'first line …'],
    ['first line\n\n', 'first line'],
    ['`/home/someone/mw/capped.sh cargo xtask check --changed` did not pass: is_called', '`/home/someone/mw/capped.sh cargo xtask …'],
    ['a'.repeat(60), `${'a'.repeat(40)} …`],
    ['[not json', '[not json'],
  ] as const) assert.equal(brief(value), said, value);
});

test('its row names the first few set and counts the rest, so a long setting never fills it', () => {
  const takes = ['a', 'b', 'c', 'd', 'e', 'f', 'g'].map((name) => ({ name, kind: 'text' }));
  const params = { a: 'one', b: 'two', c: 'three', d: 'four', e: 'five', f: 'x'.repeat(500) };
  const many = { ...greeter, meta: { name: 'x', version: '1', takes }, instances: [ran('a', 'active', params)] };
  assert.equal(settingsLine(many), 'a: one, b: two, c: three, d: four, 2 more set, 1 more as usual');
});

test('whether it runs, and as how many processes', () => {
  assert.deepEqual(stateOf(greeter), { running: true, says: 'Running' });
  assert.deepEqual(stateOf({ live: 3, instances: [] }), { running: true, says: 'Running as 3 processes' });
  assert.deepEqual(stateOf({ live: 0, instances: [ran('a', 'done')] }), { running: false, says: 'Not running' });
  assert.deepEqual(stateOf({ live: 0, instances: [ran('a', 'done'), ran('b', 'stopped')] }), { running: false, says: 'Not running (2 ended)' });
});

test('its latest run is the one begun last, and how a run went is a word', () => {
  assert.equal(latestRun(greeter)?.id, 'r2');
  assert.equal(latestRun({ runs: [] }), null);
  assert.deepEqual((['running', 'ok', 'failed', 'cancelled'] as const).map((status) => runSaid({ status })), ['Running', 'Succeeded', 'Failed', 'Cancelled']);
});

test('the list is by name, and only whoever may read what runs has it', () => {
  assert.deepEqual(ordered([{ ...greeter, name: 'std/slot' }, greeter, { ...greeter, name: 'std/fleet' }]).map((one) => one.name), ['greeter', 'std/fleet', 'std/slot']);
  assert.ok(readsRuns(['blueprints:read']));
  assert.ok(readsRuns(['blueprints']));
  assert.ok(!readsRuns(['board:read']));
  // Its line in the side panel is there where something runs in the project, and not where nothing does.
  assert.ok(listsRuns(['blueprints:read'], { applied: ['std/board'] }));
  assert.ok(!listsRuns(['blueprints:read'], { applied: [] }));
  assert.ok(!listsRuns(['blueprints:read'], undefined));
  assert.ok(!listsRuns(['board:read'], { applied: ['std/board'] }));
});

test('what new work runs is said only where it is not what runs now: a project\'s own loaded since, or what ships once it is removed', () => {
  assert.equal(newWorkSaid({ version: '19', from: 'program', finds: { version: '19', from: 'program' } }), null);
  assert.equal(newWorkSaid({ version: '19', from: 'program' }), null);
  assert.equal(
    newWorkSaid({ version: '19', from: 'program', finds: { version: '5aa1', from: 'project' } }),
    "New work here runs this resource group's own, version 5aa1.",
  );
  assert.equal(
    newWorkSaid({ version: '5aa1', from: 'project', finds: { version: '19', from: 'program' } }),
    'New work here runs the one that comes with the program, version 19.',
  );
});
