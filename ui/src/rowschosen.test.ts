import assert from 'node:assert/strict';
import { test } from 'node:test';
import { asText, chooseAll, chosenSaid, count, EVERY, flip, has, headOf, headPressed, NONE, runOf, without } from './rowschosen.ts';
import type { Field, Row } from './table.ts';

const at = (id: string, rank: number, key = '-') => ({ id, key, rank });

test('a press chooses a row and a second lets it go, and the run begins from the row pressed last', () => {
  const one = flip(NONE, at('a', 0));
  assert.deepEqual(one.ids, ['a']);
  assert.deepEqual(one.anchor, at('a', 0));
  const two = flip(one, at('c', 2));
  assert.deepEqual(two.ids, ['a', 'c']);
  assert.deepEqual(flip(two, at('a', 0)).ids, ['c']);
  assert.equal(has(two, 'c'), true);
  assert.equal(has(two, 'b'), false);
});

test('a run covers the ranks between where it began and the row pressed, either way, in one band alone', () => {
  const from = flip(NONE, at('c', 5));
  assert.deepEqual(runOf(from, at('h', 9)), { from: 5, to: 9 });
  assert.deepEqual(runOf(from, at('a', 1)), { from: 1, to: 5 });
  assert.equal(runOf(NONE, at('a', 1)), null);
  assert.equal(runOf(from, at('a', 1, '=open')), null);
  // The rows of a run are chosen, and those chosen already stay so.
  assert.deepEqual(chooseAll(flip(NONE, at('a', 0)), ['a', 'b', 'c']).ids, ['a', 'b', 'c']);
});

test('the head chooses every row the view shows, those let go of since are counted out, and a second press lets go of all', () => {
  assert.equal(count(EVERY, 450), 450);
  assert.equal(headOf(EVERY, 450), 'all');
  const less = flip(EVERY, at('b', 1));
  assert.equal(has(less, 'b'), false);
  assert.equal(has(less, 'q'), true);
  assert.equal(count(less, 450), 449);
  assert.equal(headOf(less, 450), 'some');
  assert.deepEqual(headPressed(less, 450), EVERY);
  assert.deepEqual(headPressed(EVERY, 450), NONE);
  assert.equal(headOf(NONE, 450), 'none');
  // A run over rows let go of chooses them again.
  assert.deepEqual(chooseAll(less, ['a', 'b']).ids, []);
});

test('rows taken away are let go of, and so is the run where it began at one', () => {
  const chosen = flip(flip(NONE, at('a', 0)), at('b', 1));
  assert.deepEqual(without(chosen, ['b']), { every: false, ids: ['a'], anchor: null });
  assert.equal(without(chosen, ['z']), chosen);
  assert.equal(without(EVERY, ['a']), EVERY);
});

test('rows are copied as a line of heads and a line a row, a tab between cells, nothing breaking a line inside one', () => {
  const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });
  const fields = [field('title', 'text', { required: true }), field('tags', 'list'), field('done', 'flag'), field('press', 'button')];
  const row = (id: string, data: Record<string, unknown>): Row => ({ id, number: 1, data, position: 1, created: 1, updated: 1 });
  const text = asText(fields, [row('a', { title: 'Milk\tand\nbread', tags: ['x', 'y'], done: true }), row('b', { title: 'Tea' })]);
  assert.equal(text, 'Title\tTags\tDone\nMilk and bread\tx; y\ttrue\nTea\t\t\n');
  assert.equal(chosenSaid(1, 'row', 'rows'), '1 row chosen');
  assert.equal(chosenSaid(1200, 'row', 'rows'), '1,200 rows chosen');
});
