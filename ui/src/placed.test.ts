import assert from 'node:assert/strict';
import { test } from 'node:test';
import { carriedTo, spotOf } from './placed.ts';

const standing = ['title', 'rating', 'notes', 'link', 'mood'];

test('a property carried lower stands just after the line drawn before it', () => {
  assert.deepEqual(spotOf(standing, ['rating', 'notes', 'link'], 'rating', 2), { after: 'link' });
  assert.deepEqual(spotOf(standing, ['rating', 'notes', 'link'], 'link', 1), { after: 'rating' });
});

test('a property carried to the top stands after what stands before the first line drawn, or first of all', () => {
  // What a record is known by is not drawn among them, and stays before them.
  assert.deepEqual(spotOf(standing, ['rating', 'notes', 'link'], 'link', 0), { after: 'title' });
  assert.deepEqual(spotOf(standing, ['title', 'rating', 'notes'], 'notes', 0), { first: true });
});

test('a property let go where it was is put nowhere', () => {
  assert.equal(spotOf(standing, ['rating', 'notes', 'link'], 'notes', 1), null);
  assert.equal(spotOf(standing, ['rating'], 'rating', 0), null);
});

test('the lines stand as they would while one is carried, held to the ends', () => {
  assert.deepEqual(carriedTo(['a', 'b', 'c'], 'a', 2), ['b', 'c', 'a']);
  assert.deepEqual(carriedTo(['a', 'b', 'c'], 'c', -3), ['c', 'a', 'b']);
  assert.deepEqual(carriedTo(['a', 'b', 'c'], 'b', 9), ['a', 'c', 'b']);
});
