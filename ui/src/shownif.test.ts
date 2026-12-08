import assert from 'node:assert/strict';
import { test } from 'node:test';
import { shownFor, shownOf } from './shownif.ts';

const every = { name: 'every', shown_if: { on: ['every'] } };
const at = { name: 'at', shown_if: { on: ['at'] } };
const pipeline = { name: 'pipeline' };

test('a field said to be shown only where another says a word is shown there and nowhere else', () => {
  assert.equal(shownFor(every, { on: 'every' }), true);
  assert.equal(shownFor(every, { on: 'at' }), false);
  assert.equal(shownFor(every, {}), false);
  assert.deepEqual(shownOf([pipeline, every, at], { on: 'at' }).map((one) => one.name), ['pipeline', 'at']);
});

test('a field that says nothing of where it is shown is shown everywhere', () => {
  assert.equal(shownFor(pipeline, {}), true);
  assert.equal(shownFor({ name: 'x', shown_if: {} }, {}), true);
});

test('a field whose value is said is shown still, so nothing a row holds is out of sight', () => {
  assert.equal(shownFor(every, { on: 'hand', every: '1h' }), true);
  assert.equal(shownFor(every, { on: 'hand', every: '' }), false);
});

test('one of several words, or one of the words a list holds, shows it', () => {
  const either = { name: 'branch', shown_if: { on: ['branch', 'column'] } };
  assert.equal(shownFor(either, { on: 'column' }), true);
  const listed = { name: 'note', shown_if: { tags: ['urgent'] } };
  assert.equal(shownFor(listed, { tags: ['later', 'urgent'] }), true);
  assert.equal(shownFor(listed, { tags: ['later'] }), false);
});

test('every field it names has to say one of its words', () => {
  const both = { name: 'x', shown_if: { on: ['every'], paused: ['true'] } };
  assert.equal(shownFor(both, { on: 'every', paused: true }), true);
  assert.equal(shownFor(both, { on: 'every', paused: false }), false);
});
