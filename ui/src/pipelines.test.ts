import assert from 'node:assert/strict';
import { test } from 'node:test';
import { askedOf, asksFirst, asksTriggers, hasPipelines, triggered, isPipeline, LATEST, latestOf, othersOf, pipelinesOf, refusedOf, shortName, startsOf } from './pipelines.ts';

const names = ['std/fleet', 'pipelines/check', 'std/run', 'std/fleet', 'pipelines/deploy', 'pipelines/check'];
const uses = { applied: ['std/fleet', 'pipelines/check', 'std/run'] };

test('a project’s pipelines are what has run there under pipelines/, by name, each once', () => {
  assert.deepEqual(pipelinesOf(names), [{ name: 'pipelines/check' }, { name: 'pipelines/deploy' }]);
  assert.deepEqual(pipelinesOf([]), []);
  assert.equal(isPipeline('pipelines/check'), true);
  assert.equal(isPipeline('std/pipelines/check'), false);
  assert.equal(isPipeline('pipelines/'), false);
});

test('a project’s own blueprints and what its triggers name are its pipelines too, whatever they are called', () => {
  const ran = [...names, 'check', 'greeter', 'deploy', 'check'];
  assert.deepEqual(pipelinesOf(ran, ['check', 'deploy', 'nightly']), [{ name: 'check' }, { name: 'deploy' }, { name: 'pipelines/check' }, { name: 'pipelines/deploy' }]);
  assert.deepEqual(othersOf(ran, ['check', 'deploy']), ['greeter', 'std/fleet', 'std/run']);
});

test('everything else that has run for a project is what is no pipeline, each once', () => {
  assert.deepEqual(othersOf(names), ['std/fleet', 'std/run']);
  assert.deepEqual(othersOf([]), []);
});

test('a pipeline’s row says what comes after the folder', () => {
  assert.equal(shortName('pipelines/check'), 'check');
  assert.equal(shortName('pipelines/ci/nightly'), 'ci/nightly');
  assert.equal(shortName('std/run'), 'std/run');
  assert.equal(shortName('check'), 'check');
});

test('Run asks first where the pipeline is handed something or the project runs under an environment, and only then', () => {
  assert.equal(asksFirst(0, []), false);
  assert.equal(asksFirst(1, []), true);
  assert.equal(asksFirst(0, ['dev']), true);
});

test('a pipeline’s latest runs are its instances’ own steps’ runs, the newest first, so many at most', () => {
  const run = (id: string, started: number, flow = 'main') => ({ id, flow, status: 'ok', started });
  const marks = latestOf([[run('a', 1), run('h', 9, 'on.x')], [run('b', 5)], [], [run('c', 3)]]);
  assert.deepEqual(marks.map((one) => one.run), ['b', 'c', 'a']);
  const many = latestOf([Array.from({ length: LATEST + 3 }, (_, at) => run(`r${at}`, at))]);
  assert.equal(many.length, LATEST);
  assert.equal(many[0]!.run, `r${LATEST + 2}`);
});

test('Run asks the project’s triggers for a run where they are kept for it, and applies the pipeline itself only where they are not', () => {
  assert.equal(asksTriggers(uses), false);
  assert.equal(asksTriggers(undefined), false);
  assert.equal(asksTriggers({ ...uses, applied: [...uses.applied, 'std/pipeline'] }), true);
  assert.equal(asksTriggers({ applied: ['std/pipeline-at'] }), false);
  assert.deepEqual(askedOf('shop', 'pipelines/check', { times: 2 }, 'a1'), { project: 'shop', pipeline: 'pipelines/check', with: { times: 2 }, asked: 'a1' });
});

test('a refusal the triggers say is of one asking alone, by what the press named it, and never of another press of the same person', () => {
  assert.equal(refusedOf({ asked: 'a1' }, 'a1'), true);
  assert.equal(refusedOf({ asked: 'a2' }, 'a1'), false);
  assert.equal(refusedOf({}, 'a1'), false);
  assert.equal(refusedOf(undefined, 'a1'), false);
  assert.equal(refusedOf({ asked: '' }, ''), false);
});

test('a project has its Pipelines line where its triggers are kept or a pipeline of it runs, and not where neither is', () => {
  assert.equal(hasPipelines({ applied: ['std/pipeline'] }), true);
  assert.equal(hasPipelines({ applied: ['pipelines/check'] }), true);
  assert.equal(hasPipelines({ applied: ['std/fills'] }), true);
  assert.equal(hasPipelines({ applied: ['std/fleet'] }), false);
  assert.equal(hasPipelines(undefined), false);
});

test('the pipelines a project’s triggers name are listed before they have run, each by the name its row says', () => {
  const rows = [{ data: { pipeline: 'quick', on: 'hand' } }, { data: { pipeline: '' } }, { data: { on: 'hand' } }, { data: { pipeline: 'pipelines/check' } }];
  assert.deepEqual(triggered(rows), ['quick', 'pipelines/check']);
  assert.deepEqual(pipelinesOf([...triggered(rows), 'pipelines/check', 'std/board'], triggered(rows)), [{ name: 'pipelines/check' }, { name: 'quick' }]);
});

test('what starts a pipeline is said from the rows of the triggers that name it, a paused one left out', () => {
  const rows = [
    { data: { pipeline: 'gates', on: 'hand' } },
    { data: { pipeline: 'gates', on: 'branch', branch: 'main' } },
    { data: { pipeline: 'gates', on: 'every', every: '1h', paused: true } },
    { data: { pipeline: 'deploy', on: 'column', column: 'review' } },
  ];
  assert.equal(startsOf(rows, 'gates'), 'by hand; as main moves');
  assert.equal(startsOf(rows, 'deploy'), 'as a card comes to review');
  assert.equal(startsOf(rows, 'nightly'), '');
});
