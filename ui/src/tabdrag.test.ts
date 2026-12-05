import assert from 'node:assert/strict';
import { test } from 'node:test';
import { FASTEST, NEAR_END, rolled, shifted, slotAt } from './tabdrag.ts';

const moves = (keys: string[], held: string, gap: number | null) => Object.fromEntries(shifted(keys, held, gap));

test('carried along its own row, the tabs it passes move a place back towards where it came from, and no others', () => {
  const row = ['a', 'b', 'c', 'd', 'e'];
  // At its own place nothing moves.
  assert.deepEqual(moves(row, 'b', 1), {});
  // b carried to after d: c and d move a place left into the room it left.
  assert.deepEqual(moves(row, 'b', 3), { c: -1, d: -1 });
  // To the very end.
  assert.deepEqual(moves(row, 'b', 4), { c: -1, d: -1, e: -1 });
  // d carried to the very start: a, b and c move a place right.
  assert.deepEqual(moves(row, 'd', 0), { a: 1, b: 1, c: 1 });
});

test('a row the tab is carried out of closes up behind it, and one it is carried over opens a place for it', () => {
  assert.deepEqual(moves(['a', 'b', 'c'], 'a', null), { b: -1, c: -1 });
  assert.deepEqual(moves(['a', 'b', 'c'], 'c', null), {});
  assert.deepEqual(moves(['x', 'y', 'z'], 'a', 1), { y: 1, z: 1 });
  assert.deepEqual(moves(['x', 'y', 'z'], 'a', 0), { x: 1, y: 1, z: 1 });
  assert.deepEqual(moves(['x', 'y', 'z'], 'a', 3), {});
  // A row it is not over, and was never in, is left as it is.
  assert.deepEqual(moves(['x', 'y'], 'a', null), {});
  // The only tab of its row has nobody to move.
  assert.deepEqual(moves(['a'], 'a', 0), {});
});

test('a held tab takes the place it is nearest, a neighbour\'s once it is over more than half of it, and none past either end', () => {
  // Places 100 apart from 10; four other tabs make five places, 0 to 4.
  const cases: [string, number, number][] = [
    ['where it started', 110, 1],
    ['less than half over the next', 159, 1],
    ['more than half over the next', 161, 2],
    ['well before the first', -400, 0],
    ['far past the last', 2000, 4],
    ['at the last place', 410, 4],
  ];
  for (const [what, left, want] of cases) assert.equal(slotAt(left, 10, 100, 4), want, what);
  assert.equal(slotAt(50, 10, 0, 3), 3, 'a row with no width to its places is put down at its end');
});

test('a row is scrolled while the pointer is held near an end it can still scroll to, the faster the nearer, and never past the end', () => {
  const [start, end] = [100, 700];
  assert.equal(rolled(400, start, end, 50, 300), 0, 'in the middle, nothing');
  assert.equal(rolled(start + NEAR_END + 1, start, end, 50, 300), 0, 'just clear of the start, nothing');
  assert.ok(rolled(start + 30, start, end, 50, 300) < 0, 'near the start, back');
  assert.equal(rolled(start, start, end, 50, 300), -FASTEST, 'at the very start, the fastest back');
  assert.equal(rolled(start - 200, start, end, 50, 300), -FASTEST, 'past the start, no faster');
  assert.ok(Math.abs(rolled(start + 30, start, end, 50, 300)) < Math.abs(rolled(start + 5, start, end, 50, 300)), 'nearer is faster');
  assert.equal(rolled(start + 5, start, end, 0, 300), 0, 'at the start already, nothing');
  assert.equal(rolled(start, start, end, 3, 300), -3, 'never past the start');
  assert.equal(rolled(end - 5, start, end, 50, 300) > 0, true, 'near the end, on');
  assert.equal(rolled(end, start, end, 300, 300), 0, 'at the end already, nothing');
  assert.equal(rolled(end, start, end, 295, 300), 5, 'never past the end');
  assert.equal(rolled(start, start, start + 100, 50, 300), 0, 'a row too narrow to have ends to hold the pointer at, nothing');
});
