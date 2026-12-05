import assert from 'node:assert/strict';
import { test } from 'node:test';
import { madeOf, outputSaid, outputWhole, rowOf, rowSaid, rowsWritten } from './made.ts';

const record = (created: number, updated = created) => ({ id: 'shop-build-times-4', project: 'shop', collection: 'build-times', number: 4, data: { title: 'build cli' }, created, updated });
const step = (output: unknown, more: Partial<{ status: string; error: string | null; tolerated: boolean; started: number }> = {}) => ({ status: 'ok', started: 100, output, error: null, ...more });

test('a step that hands back a row it made added it, one it wrote changed it, and one it only read names it', () => {
  assert.deepEqual(rowOf(record(105), 100), { id: 'shop-build-times-4', project: 'shop', collection: 'build-times', did: 'added' });
  assert.equal(rowOf(record(50, 104), 100)?.did, 'changed');
  assert.equal(rowOf(record(50, 60), 100)?.did, 'named');
  assert.equal(rowSaid({ id: 'shop-build-times-4', project: 'shop', collection: 'build-times', did: 'added' }), 'Added row shop-build-times-4');
  assert.equal(rowSaid({ id: 'shop-7', project: 'shop', collection: 'board', did: 'changed' }), 'Changed row shop-7');
  assert.equal(rowSaid({ id: 'shop-7', project: 'shop', collection: 'board', did: 'named' }), 'Row shop-7');
});

test('an output that is no row is no row, however much like one it is', () => {
  assert.equal(rowOf({ id: 'shop-4', project: 'shop', collection: 'x' }, 0), null, 'no fields and no time it was made');
  assert.equal(rowOf({ id: 'in_1', data: {}, created: 1 }, 0), null);
  assert.equal(rowOf(null, 0), null);
  assert.equal(rowOf([record(1)], 0), null);
});

test('the Made of a row step says the row, and opens to the whole of it', () => {
  const made = madeOf(step(record(120)));
  assert.equal(made.words, 'Added row shop-build-times-4');
  assert.equal(made.row?.did, 'added');
  assert.equal(made.more, true);
});

test('what a step shaped is said as its fields, what is empty left out', () => {
  assert.equal(outputSaid({ fields: { title: 'build cli', seconds: 201 }, refused: [] }), 'fields: title: build cli, seconds: 201');
  const made = madeOf(step({ fields: { title: 'build cli', seconds: 201 }, refused: [] }));
  assert.deepEqual(made, { words: 'fields: title: build cli, seconds: 201', row: null, failed: false, more: false });
});

test('an output of several parts says each by its name, and anything deeper by how much there is', () => {
  const contract = { contract: { name: 'Build times', fills: 'build-times', source: { kind: 'event' } }, on: true, made: false, declare: { name: 'build-times' } };
  const made = madeOf(step(contract));
  assert.equal(made.words, 'contract: 3 things; on: true; made: false; declare: (name: build-times)');
  assert.equal(made.more, true, 'what was not said is in its row, opened');
  assert.equal(outputSaid({ chosen: [{ id: 'a' }] }), 'chosen: 1 thing');
  assert.equal(outputSaid(['one', 'two']), 'one, two');
  assert.equal(outputSaid('first\nsecond'), 'first …');
  assert.equal(madeOf(step('first\nsecond')).more, true);
});

test('a step that gave nothing made nothing, and says nothing', () => {
  for (const output of [null, {}, [], '', { refused: [] }]) assert.deepEqual(madeOf(step(output)), { words: '', row: null, failed: false, more: false }, JSON.stringify(output));
});

test('a long line is cut, and opens to the whole of it', () => {
  const made = madeOf(step({ said: 'x'.repeat(300) }));
  assert.equal(made.words.length, 140);
  assert.ok(made.words.endsWith('…'));
  assert.equal(made.more, true);
});

test('a step that failed says why, and one let fail says it was', () => {
  assert.deepEqual(madeOf(step(null, { status: 'failed', error: 'exited with code 2\nbroken' })), { words: 'exited with code 2', row: null, failed: true, more: true });
  assert.equal(madeOf(step(null, { status: 'failed', error: 'broken', tolerated: true })).words, 'Let fail: broken');
  assert.equal(madeOf(step(null, { status: 'failed', error: 'broken' })).more, false);
});

test('a call says what the blueprint it called answered, without the process it started', () => {
  assert.equal(madeOf(step({ instance: 'in_1', data: { commit: 'abc' } }), true).words, 'data: commit: abc');
  assert.equal(madeOf(step({ instance: 'in_1', none: 'no train of abcdef01 is kept' }), true).words, 'none: no train of abcdef01 is kept');
  assert.equal(madeOf(step({ instance: 'in_1' }), true).words, 'Answered nothing');
  assert.equal(madeOf(step({ instance: 'in_1' }, { status: 'running' }), true).words, '');
  assert.equal(madeOf(step({ instance: 'in_1' })).words, 'instance: in_1', 'a step that is no call says all it gave');
});

test('the rows a run wrote are each said once, those only named left out', () => {
  const made = [madeOf(step(record(120))), madeOf(step({ fields: {} })), madeOf(step(record(130))), madeOf(step({ ...record(20, 30), id: 'shop-build-times-1' }))];
  assert.deepEqual(rowsWritten(made).map((one) => one.id), ['shop-build-times-4']);
});

test('the whole of what a step gave is each part on a line, words of several lines as they were printed', () => {
  assert.equal(outputWhole({ code: 0, stdout: 'one\ntwo\n', said: { a: 1 } }), 'code: 0\nstdout:\n  one\n  two\nsaid: {\n    "a": 1\n  }');
  assert.equal(outputWhole('as it is'), 'as it is');
  assert.equal(outputWhole([1, 2]), '[\n  1,\n  2\n]');
});
