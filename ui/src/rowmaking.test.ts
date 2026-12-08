import assert from 'node:assert/strict';
import { test } from 'node:test';
import { asksMore, given, says, stillNeeded } from './rowmaking.ts';
import type { Field } from './table.ts';

const field = (name: string, kind = 'text', more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });

test('a table that asks nothing but a title has a row made by its title alone, as Notion makes one', () => {
  const fields = [field('title', 'text', { required: true }), field('notes'), field('due', 'date')];
  assert.equal(asksMore(fields, 'title'), false);
  assert.deepEqual(stillNeeded(fields, { title: 'Shelves' }), []);
});

test('a table that asks more of every row is held until each required field says something, in its order', () => {
  const fields = [field('title', 'text', { required: true }), field('who', 'actor', { required: true }), field('size', 'number', { required: true })];
  assert.equal(asksMore(fields, 'title'), true);
  assert.deepEqual(stillNeeded(fields, { title: 'Shelves' }).map((one) => one.name), ['who', 'size']);
  assert.deepEqual(stillNeeded(fields, { title: 'Shelves', who: 'agent:helper', size: 0 }), []);
});

test('words of nothing but spaces, an empty list and nothing at all say nothing; a zero and a No say something', () => {
  assert.equal(says('  '), false);
  assert.equal(says([]), false);
  assert.equal(says(null), false);
  assert.equal(says(undefined), false);
  assert.equal(says(0), true);
  assert.equal(says(false), true);
  assert.equal(says(['a']), true);
});

test('a button and what a table keeps for itself are never asked of a row being made', () => {
  const fields = [field('title', 'text', { required: true }), field('go', 'button', { required: true }), field('turns', 'number', { required: true, hidden: true, quiet: true })];
  assert.deepEqual(stillNeeded(fields, { title: 'x' }), []);
});

test('a row is made with what was given that says something, and nothing else', () => {
  assert.deepEqual(given({ title: 'Shelves', notes: '', tags: [], size: 0, who: null }), { title: 'Shelves', size: 0 });
});
