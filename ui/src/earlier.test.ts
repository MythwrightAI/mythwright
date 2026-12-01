import assert from 'node:assert/strict';
import { test } from 'node:test';
import { earlierOf, fieldCalled } from './earlier.ts';

test('a line leads to the earlier text of each field its change kept, but for one it says from and to itself', () => {
  assert.deepEqual(earlierOf({ data: { earlier: ['body'] } }), ['body']);
  assert.deepEqual(earlierOf({ data: { earlier: ['title', 'body'], was: { title: 'Bread' } } }), ['body']);
  assert.deepEqual(earlierOf({ data: { earlier: ['title'], was: { title: 'Bread' } } }), []);
  assert.deepEqual(earlierOf({ data: { earlier: 'body' } }), [], 'nothing that is not a list of names');
  assert.deepEqual(earlierOf({ data: null }), []);
  assert.deepEqual(earlierOf({}), []);
});

test('a field is called by its name in words', () => {
  assert.equal(fieldCalled('body'), 'Body');
  assert.equal(fieldCalled('long_notes'), 'Long notes');
});
