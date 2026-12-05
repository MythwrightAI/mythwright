import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { GraphNode, Step } from './api.ts';
import { actionOf, noStepsSaid, opensInto, stepFields, stepLines, stepRows, underStep } from './steprows.ts';

const step = (name: string, status: Step['status'], started: number, finished: number | null, more: Partial<Step> = {}): Step => ({
  run: 'run_1',
  step: name,
  status,
  attempt: 1,
  tolerated: false,
  output: null,
  error: null,
  started,
  finished,
  ...more,
});

const node = (name: string, kind: GraphNode['kind'], target: string, layer: number) => ({ id: `main/${name}`, group: 'main', name, kind, target, layer, description: null }) as GraphNode;

// What a round of a pipeline that fills a table ran (`std/fill`): its contract read, a blueprint of its own called to shape what came, the
// row shaped and written. A blueprint decides each, so the run says what each was decided as.
const row = { id: 'shop-build-times-4', project: 'shop', collection: 'build-times', number: 4, data: { title: 'build cli' }, created: 112, updated: 112 };
const fill = {
  id: 'run_1',
  flow: 'main',
  revision: 'r1',
  started: 100,
  finished: 120,
  status: 'ok',
  steps: [
    step('contract', 'ok', 100, 101, { output: { on: true }, decided: { do: 'fill.contract' } }),
    step('shaped-by', 'ok', 101, 109, { output: { instance: 'in_2', data: { commit: 'abc' } }, decided: { do: 'call' } }),
    step('shaped', 'ok', 109, 109, { output: { fields: { title: 'build cli' }, refused: [] }, decided: { do: 'fill.shape' } }),
    step('row', 'ok', 110, 113, { output: row, decided: { do: 'record.add' } }),
  ],
};

test("a round's steps are its rows, each with what it did, when, how long and what it made", () => {
  const lines = stepLines(fill, null, 200);
  const rows = stepRows(lines, null, 'main', 200);
  assert.deepEqual(
    rows.map((one) => [one.data.title, one.data.status, one.data.action, one.data.started, one.data.took, one.data.made]),
    [
      ['contract', 'ok', 'fill.contract', 100, 1, 'on: true'],
      // A step that ended keeps only its key and action of what it was decided as (`runner::asked`): the call's blueprint is its child's.
      ['shaped-by', 'ok', 'call', 101, 8, 'data: commit: abc'],
      ['shaped', 'ok', 'fill.shape', 109, 0, 'fields: title: build cli'],
      ['row', 'ok', 'record.add', 110, 3, 'Added row shop-build-times-4'],
    ],
  );
  assert.equal(lines[3]!.made.row?.id, 'shop-build-times-4');
  assert.deepEqual(rows.map((one) => one.id), ['run_1/contract', 'run_1/shaped-by', 'run_1/shaped', 'run_1/row']);
});

test('a row opens only where there is more to it than its line: a log, the whole of what it gave, a call', () => {
  const lines = stepLines(fill, null, 200);
  assert.deepEqual(lines.map((line) => opensInto(line, false)), [false, true, false, true]);
  assert.equal(opensInto(lines[0]!, true), true, 'one that wrote to its log opens into it');
});

test("a task's steps are under it, a call is said by what it calls, and a stage not come to is a row that has not begun", () => {
  const run = {
    id: 'run_2',
    flow: 'main',
    revision: 'r2',
    started: 100,
    finished: null,
    status: 'running',
    steps: [step('build', 'ok', 100, 160), step('build.compile', 'ok', 100, 130), step('tests', 'failed', 160, 200, { tolerated: true, error: 'exited with code 2' }), step('deploy', 'running', 200, null, { output: { instance: 'in_child' } })],
  };
  const graph = { nodes: [node('build', 'task', '', 0), node('build.compile', 'action', 'shell', 1), node('tests', 'action', 'shell', 2), node('deploy', 'call', 'ship-it', 3), node('notify', 'action', 'emit', 4)] };
  const lines = stepLines(run, graph, 260);
  const rows = stepRows(lines, graph, 'main', 260);
  assert.deepEqual(
    rows.map((one) => [one.data.title, one.data.status, one.data.action, one.data.took, underStep(one)]),
    [
      ['build', 'ok', 'task', 60, null],
      ['build.compile', 'ok', 'shell', 30, 'run_2/build'],
      ['tests', 'let fail', 'shell', 40, null],
      ['deploy', 'running', 'call ship-it', 60, null],
      ['notify', 'waiting', 'emit', null, null],
    ],
  );
  assert.equal(rows[2]!.data.made, 'Let fail: exited with code 2');
  assert.equal(rows[3]!.data.made, '', 'a call under way has answered nothing yet');
  assert.equal(opensInto(lines[4]!, false), false, 'what has not begun opens into nothing');
});

test('the action a step did, where its blueprint or its text says it', () => {
  assert.equal(actionOf({ decided: { do: 'record.add' } }, undefined, false), 'record.add');
  assert.equal(actionOf(null, { kind: 'action', target: 'shell' }, false), 'shell');
  assert.equal(actionOf(null, { kind: 'spawn', target: 'watcher' }, true), 'spawn watcher');
  assert.equal(actionOf(null, undefined, false), '');
  assert.equal(actionOf({ decided: { do: 'call', with: { blueprint: 'deploy' } } as Step['decided'] }, undefined, false), 'call deploy', 'a call its blueprint decided, whose output named no child');
});

test('a run whose text says no action has no Action column', () => {
  const plain = stepRows(stepLines({ ...fill, steps: [step('one', 'ok', 1, 2)] }, null, 3), null, 'main', 3);
  assert.ok(!stepFields(plain).some((one) => one.name === 'action'));
  assert.ok(stepFields(stepRows(stepLines(fill, null, 200), null, 'main', 200)).some((one) => one.name === 'action'));
});

test('a run with no step to draw says so: none begun yet, or how it ended with none, and what it answered', () => {
  assert.equal(noStepsSaid({ status: 'running' }), 'No step has started yet.');
  assert.equal(noStepsSaid({ status: 'ok', outputs: { data: { commit: 'abc' } } }), 'It ended with no steps of its own, answering data: commit: abc.');
  assert.equal(noStepsSaid({ status: 'ok', outputs: null }), 'It ended with no steps of its own, answering nothing.');
  assert.equal(noStepsSaid({ status: 'failed', outputs: {} }), 'It ended failed with no steps of its own, answering nothing.');
});

test('a step says where it stands against what it is meant to reach, stuck once on track runs past its moment', async () => {
  const { nextStuck, trackOf } = await import('./steprows.ts');
  const step = (track: { track: import('./gave.ts').TrackWord; desired: string | null; stuck_at?: number | null }) => ({ track });
  assert.equal(trackOf(step({ track: 'not_reached', desired: 'a row' }), 0), 'not reached');
  assert.equal(trackOf(step({ track: 'on_track', desired: 'ended', stuck_at: 500 }), 499), 'on track');
  assert.equal(trackOf(step({ track: 'on_track', desired: 'ended', stuck_at: 500 }), 500), 'stuck', 'no event says it: the page works it out');
  assert.equal(trackOf({}, 0), null, 'a step the daemon judged nothing of');
  assert.equal(nextStuck([step({ track: 'on_track', desired: 'x', stuck_at: 900 }), step({ track: 'on_track', desired: 'x', stuck_at: 400 }), step({ track: 'stuck', desired: 'x', stuck_at: 100 })], 200), 400);
  assert.equal(nextStuck([step({ track: 'reached', desired: 'x' })], 200), null);
});

test('what a step is meant to reach and where it stands are columns only where some step says them', () => {
  const said = stepRows(stepLines(fill, null, 200), null, 'main', 200);
  assert.ok(!stepFields(said).some((one) => one.name === 'track' || one.name === 'desired'), 'a run from a daemon that judged nothing');
});
