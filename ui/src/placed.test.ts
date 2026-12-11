import assert from 'node:assert/strict';
import { test } from 'node:test';
import { carriedTo, placeAt, spanOf, spotOf } from './placed.ts';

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

test('a line that draws nothing of its own stands where its parts are, and one carried goes after each line whose middle it passed', () => {
  // A property's line is its name and its value, each a cell of the grid: its own box is nothing, at the window's top.
  const nothing = { top: 0, bottom: 0 };
  const lines = [spanOf(nothing, [{ top: 100, bottom: 120 }, { top: 98, bottom: 126 }]), spanOf(nothing, [{ top: 134, bottom: 154 }, nothing]), spanOf({ top: 170, bottom: 190 }, [])];
  assert.deepEqual(lines, [{ top: 98, bottom: 126 }, { top: 134, bottom: 154 }, { top: 170, bottom: 190 }]);
  assert.equal(placeAt(lines, 90), 0, 'above them all: first');
  assert.equal(placeAt(lines, 115), 1, 'past the first middle');
  assert.equal(placeAt(lines, 200), 3, 'below them all: last');
  // Read by their own boxes, every line was above the pointer, and a line pressed went to the bottom (card 1211).
  assert.equal(placeAt([nothing, nothing, nothing], 115), 3);
});
