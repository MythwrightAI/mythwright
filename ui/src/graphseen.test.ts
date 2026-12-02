import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Spots } from './graphseen.ts';

/** Things seen at these places and sizes, the grid made of them on a stage of 400 by 300. */
function spotted(seen: [number, number, number][]): Spots {
  const spots = new Spots();
  spots.size(seen.length);
  seen.forEach(([x, y, r], i) => {
    spots.x[i] = x;
    spots.y[i] = y;
    spots.r[i] = r;
  });
  spots.index(400, 300);
  return spots;
}

test('a point is on the thing whose dot, and a few pixels about it, holds it, the nearest of two', () => {
  const spots = spotted([
    [100, 100, 5],
    [112, 100, 5],
    [300, 200, 16],
  ]);
  assert.equal(spots.at(100, 100), 0);
  assert.equal(spots.at(104, 102), 0);
  assert.equal(spots.at(108, 100), 1, 'nearer the second');
  assert.equal(spots.at(100, 108), 0, 'a few pixels past its edge');
  assert.equal(spots.at(100, 120), null, 'too far from any');
  assert.equal(spots.at(319, 200), 2, 'a large dot reaches across the cells it lies over');
  assert.equal(spots.at(-5, 10), null, 'off the stage');
});

test('a thing not seen, or wholly off the stage, is on no point; one partly on it still is', () => {
  const spots = spotted([
    [50, 50, -1],
    [-40, 10, 5],
    [-3, 150, 6],
  ]);
  assert.equal(spots.at(50, 50), null, 'behind whoever looks');
  assert.equal(spots.at(0, 10), null);
  assert.equal(spots.at(2, 150), 2);
});

test('many things in one place are all found, and the grid is made again as they move', () => {
  const many: [number, number, number][] = Array.from({ length: 5000 }, (_, i) => [(i * 37) % 400, (i * 53) % 300, 3]);
  const spots = spotted(many);
  for (const i of [0, 17, 4999]) {
    const [x, y] = many[i]!;
    const found = spots.at(x, y)!;
    assert.ok(Math.hypot(many[found]![0] - x, many[found]![1] - y) === 0, `the thing at ${x}, ${y}`);
  }
  spots.x[0] = 390;
  spots.y[0] = 290;
  spots.index(400, 300);
  assert.equal(spots.at(390, 290), 0);
});
