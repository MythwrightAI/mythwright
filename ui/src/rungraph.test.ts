import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Step } from './gave.ts';
import type { Box } from './laidout.ts';
import { calledOf, extentOf, fitted, NODE, placeOf, runGraphOf, shownBoxes, zoomed } from './rungraph.ts';

const step = (key: string, started: number, finished: number | null, status: Step['status'] = 'ok', action?: string): Step => ({
  run: 'r',
  step: key,
  status,
  attempt: 1,
  tolerated: false,
  output: null,
  error: null,
  started,
  finished,
  decided: action ? { do: action } : null,
});
const box = (key: string, lit: Box['lit'], says = ''): Box => ({ key, says, lit, step: lit === 'not run' ? null : key, extra: false });

test('four steps one after another are four columns, each needing the one before', () => {
  const steps = [step('contract', 0, 10, 'ok', 'text.read'), step('shaped-by', 10, 20), step('shaped', 20, 35), step('row', 35, 40, 'ok', 'record.put')];
  const graph = runGraphOf(steps.map((one) => box(one.step, 'ok')), steps, [], 100);
  assert.deepEqual(graph.nodes.map((one) => [one.key, one.column, one.row]), [
    ['contract', 0, 0],
    ['shaped-by', 1, 0],
    ['shaped', 2, 0],
    ['row', 3, 0],
  ]);
  assert.deepEqual(graph.edges, [
    { from: 'contract', to: 'shaped-by' },
    { from: 'shaped-by', to: 'shaped' },
    { from: 'shaped', to: 'row' },
  ]);
  assert.deepEqual([graph.columns, graph.rows], [4, 1]);
  assert.deepEqual([graph.nodes[0]!.action, graph.nodes[0]!.took, graph.nodes[3]!.action], ['text.read', 10, 'record.put']);
});

test('steps that ran side by side stand in one column, and what came after needs each of them', () => {
  const steps = [step('fetch', 0, 10), step('lint', 10, 30), step('test', 12, 40), step('ship', 41, 50)];
  const graph = runGraphOf(steps.map((one) => box(one.step, 'ok')), steps, [], 100);
  assert.deepEqual(graph.nodes.map((one) => [one.key, one.column, one.row]), [
    ['fetch', 0, 0],
    ['lint', 1, 0],
    ['test', 1, 1],
    ['ship', 2, 0],
  ]);
  assert.deepEqual(graph.edges.filter((one) => one.to === 'ship'), [
    { from: 'lint', to: 'ship' },
    { from: 'test', to: 'ship' },
  ]);
  assert.equal(graph.rows, 2);
});

test('a step the run did not take stands beside the one it took in its place, needing what that needs', () => {
  const steps = [step('contract', 0, 5), step('shaped', 5, 9), step('row', 9, 12)];
  const graph = runGraphOf([box('contract', 'ok'), box('shaped', 'ok'), box('had', 'not run'), box('row', 'ok')], steps, [], 100);
  assert.deepEqual(graph.nodes.map((one) => [one.key, one.column, one.row]), [
    ['contract', 0, 0],
    ['shaped', 1, 0],
    ['had', 2, 1],
    ['row', 2, 0],
  ]);
  assert.deepEqual(graph.edges.filter((one) => one.from === 'shaped'), [
    { from: 'shaped', to: 'had' },
    { from: 'shaped', to: 'row' },
  ]);
});

test('what the run never came to follows in columns of its own, and a failed step stands as it failed', () => {
  const steps = [step('contract', 0, 5), step('shaped', 5, 9, 'failed')];
  const graph = runGraphOf([box('contract', 'ok'), box('shaped', 'failed'), box('row', 'not run')], steps, [], 100);
  assert.deepEqual(graph.nodes.map((one) => [one.key, one.lit, one.column, one.took]), [
    ['contract', 'ok', 0, 5],
    ['shaped', 'failed', 1, 4],
    ['row', 'not run', 2, null],
  ]);
  assert.deepEqual(graph.edges.at(-1), { from: 'shaped', to: 'row' });
});

test('a step that stands for many is one node of them all, called by how many; one still running is timed to now', () => {
  const steps = [step('rows-1', 0, 4), step('rows-2', 4, 9), step('rows-3', 9, null, 'running')];
  const graph = runGraphOf([box('rows-', 'running', 'write each row')], steps, [], 20);
  assert.equal(graph.nodes.length, 1);
  assert.equal(graph.nodes[0]!.steps.length, 3);
  assert.equal(graph.nodes[0]!.took, 20);
  assert.equal(calledOf(graph.nodes[0]!), 'write each row (3)');
  assert.equal(calledOf({ key: 'rows-', says: '', steps: [] }), 'rows');
});

test('where its graph says what each step needs, the columns are those', () => {
  const steps = [step('a', 0, 1), step('b', 1, 2), step('c', 2, 3)];
  const graph = runGraphOf(steps.map((one) => box(one.step, 'ok')), steps, [{ from: 'a', to: 'c' }, { from: 'a', to: 'b' }], 10);
  assert.deepEqual(graph.nodes.map((one) => [one.key, one.column]), [
    ['a', 0],
    ['b', 1],
    ['c', 1],
  ]);
  assert.deepEqual(graph.edges, [{ from: 'a', to: 'c' }, { from: 'a', to: 'b' }]);
});

test('nodes are placed left to right, a column about the middle of the tallest; the graph fits its canvas and zooms about a point', () => {
  assert.deepEqual(placeOf({ column: 1, row: 0 }, 1, 2), { x: NODE.width + NODE.across, y: (NODE.height + NODE.down) / 2 });
  const extent = extentOf({ columns: 4, rows: 1 });
  assert.deepEqual(extent, { width: 4 * NODE.width + 3 * NODE.across, height: NODE.height });
  const small = fitted(extent, { width: 600, height: 400 });
  assert.ok(small.k < 1 && small.dx >= 32 - 0.01 && small.dx + extent.width * small.k <= 600 - 32 + 0.01, JSON.stringify(small));
  assert.equal(fitted(extent, { width: 4000, height: 900 }).k, 1, 'never drawn larger than itself');
  const twice = zoomed({ k: 1, dx: 0, dy: 0 }, 2, { x: 100, y: 50 });
  assert.deepEqual(twice, { k: 2, dx: -100, dy: -50 }, 'the point zoomed about stays where it is');
  assert.equal(zoomed({ k: 2.9, dx: 0, dy: 0 }, 2, { x: 0, y: 0 }).k, 3);
});

test('a view that leaves steps out draws only the boxes of those it shows, a fan by any step of it; one that leaves none out draws every box', () => {
  const boxes: Box[] = ['read', 'check-', 'write'].map((key) => ({ key, says: '', lit: 'ok', step: null, extra: false }));
  assert.deepEqual(shownBoxes(boxes, null).map((one) => one.key), ['read', 'check-', 'write']);
  assert.deepEqual(shownBoxes(boxes, new Set(['check-2'])).map((one) => one.key), ['check-']);
  assert.deepEqual(shownBoxes(boxes, new Set(['read', 'write'])).map((one) => one.key), ['read', 'write']);
  assert.deepEqual(shownBoxes(boxes, new Set()).map((one) => one.key), []);
});
