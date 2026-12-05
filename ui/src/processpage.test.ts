import assert from 'node:assert/strict';
import { test } from 'node:test';
import { beganBy, laidRows, runRows, triggerSaid } from './processpage.ts';
import type { Run } from './gave.ts';

const run = (id: string, more: Partial<Run>): Run => ({ id, instance: 'p', flow: 'main', revision: 'r', status: 'ok', event: null, outputs: null, error: null, started: 1000, finished: 1500, ...more });

test("a run's row says what set it off, who did, and how long it took", () => {
  const heard = run('r2', { flow: 'on.heard', event: { topic: 'build.ran', source: { actor: 'key:k1' } }, status: 'running', error: null, finished: null });
  const rows = runRows([heard, run('r1', {})], 2000, (actor) => (actor === 'key:k1' ? 'the key insights' : null));
  assert.deepEqual(rows[0]?.data, { title: 'r2', began: 1000, status: 'running', trigger: 'heard: build.ran', by: 'the key insights', took: 1000, error: '' });
  assert.deepEqual(rows[1]?.data, { title: 'r1', began: 1000, status: 'ok', trigger: 'its own steps, as it was applied', by: '', took: 500, error: '' });
  assert.equal(triggerSaid({ flow: 'on.started', event: null }), 'started');
  assert.equal(runRows([run('r3', { status: 'failed', finished: null })], 2000)[0]?.data.took, null, 'one that says not when it ended says nothing of how long');
  assert.equal(beganBy({ event: { source: { actor: 'user:u1' } } }, () => null), 'user:u1', 'one nobody names is said by its actor');
});

test('steps laid out are rows by flow, its housekeeping after the rest', () => {
  const rows = laidRows([
    { flow: 'main', laid_out: false, housekeeping: true, runs: 1, more: 0, steps: [{ key: 'table', ended: 1, failed: 0, not_run: 0 }] },
    { flow: 'heard', laid_out: true, housekeeping: false, runs: 2, more: 0, steps: [{ key: 'row', says: 'write the row', ended: 1, failed: 1, not_run: 0 }] },
  ]);
  assert.deepEqual(
    rows.map((row) => [row.id, row.data.flow, row.data.says, row.data.ended, row.data.failed]),
    [
      ['heard/row', 'on heard', 'write the row', 1, 1],
      ['main/table', 'its own steps', '', 1, 0],
    ],
  );
});
