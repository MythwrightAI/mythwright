import assert from 'node:assert/strict';
import { test } from 'node:test';
import { boxesOf, flowOf, standsFor } from './laidout.ts';
import type { LaidOut } from './laidout.ts';
import type { Step } from './gave.ts';

const step = (key: string, status: Step['status']): Step => ({ run: 'r', step: key, status, attempt: 1, tolerated: false, output: null, error: null, started: 1, finished: null });

const fill: LaidOut = {
  runs: 2,
  flows: [
    {
      flow: 'heard',
      laid_out: true,
      housekeeping: false,
      runs: 2,
      more: 0,
      steps: [
        { key: 'contract', says: 'read the contract', ended: 2, failed: 0, not_run: 0 },
        { key: 'shaped-by', says: 'shape by its own blueprint', ended: 0, failed: 0, not_run: 2 },
        { key: 'shaped', says: 'shape the fields', ended: 2, failed: 0, not_run: 0 },
        { key: 'row', says: 'write the row', ended: 1, failed: 1, not_run: 0 },
      ],
    },
  ],
};

test("a run's boxes are its flow's steps laid out, each lit by the step it stands for, one never decided not run", () => {
  const run = { flow: 'on.heard', steps: [step('contract', 'ok'), step('shaped', 'ok'), step('row', 'running')] };
  const lit = boxesOf(fill, run).map((box) => [box.key, box.lit, box.extra]);
  assert.deepEqual(lit, [
    ['contract', 'ok', false],
    ['shaped-by', 'not run', false],
    ['shaped', 'ok', false],
    ['row', 'running', false],
  ]);
});

test('a step nothing lays out is drawn where it began among the others', () => {
  const run = { flow: 'on.heard', steps: [step('contract', 'ok'), step('table', 'ok'), step('shaped', 'failed')] };
  const keys = boxesOf(fill, run).map((box) => `${box.key}:${box.lit}${box.extra ? '+' : ''}`);
  assert.deepEqual(keys, ['contract:ok', 'table:ok+', 'shaped-by:not run', 'shaped:failed', 'row:not run']);
});

test('a flow nothing lays out has each of its steps a box of its own, and a dashed key stands for those it begins', () => {
  const boxes = boxesOf(fill, { flow: 'main', steps: [step('contract', 'ok'), step('table', 'ok')] });
  assert.deepEqual(boxes.map((box) => [box.key, box.extra]), [['contract', true], ['table', true]]);
  assert.equal(flowOf({ flow: 'on.heard' }), 'heard');
  assert.ok(standsFor('run-', 'run-shop-fills-1') && !standsFor('row', 'rows'));
  const worst = boxesOf({ runs: 1, flows: [{ ...fill.flows[0]!, flow: 'main', steps: [{ key: 'run-', ended: 0, failed: 0, not_run: 0 }] }] }, { flow: 'main', steps: [step('run-a', 'ok'), step('run-b', 'failed')] });
  assert.equal(worst[0]?.lit, 'failed', 'the worst of the steps a dashed key stands for');
});
