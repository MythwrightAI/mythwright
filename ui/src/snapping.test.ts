import assert from 'node:assert/strict';
import { test } from 'node:test';
import { gaps, placeAmong, snapped } from './snapping.ts';

const sibling = { x: 100, y: 0, width: 80, height: 40 };

test('a box moved near a neighbour is brought onto its edge or middle, with a guide where they meet', () => {
  const near = snapped({ x: 3, y: 60, width: 50, height: 20 }, { x: 'both', y: 'both' }, [sibling], 5);
  assert.deepEqual(near.box, { x: 3, y: 60, width: 50, height: 20 }, 'nothing within five pixels');
  const meet = snapped({ x: 97, y: 60, width: 50, height: 20 }, { x: 'both', y: 'none' }, [sibling], 5);
  assert.equal(meet.box.x, 100, 'left onto left');
  assert.deepEqual(meet.guides, [{ axis: 'x', at: 100, from: 0, to: 80 }]);
  const middle = snapped({ x: 113, y: 60, width: 50, height: 20 }, { x: 'both', y: 'none' }, [sibling], 5);
  assert.equal(middle.box.x + middle.box.width / 2, 140, 'middle onto middle');
});

test('a box resized from one side moves that side alone onto what is near', () => {
  const right = snapped({ x: 0, y: 60, width: 177, height: 20 }, { x: 'end', y: 'none' }, [sibling], 5);
  assert.deepEqual(right.box, { x: 0, y: 60, width: 180, height: 20 }, 'its right onto the right of the one above');
  const left = snapped({ x: 102, y: 60, width: 50, height: 20 }, { x: 'start', y: 'none' }, [sibling], 5);
  assert.deepEqual(left.box, { x: 100, y: 60, width: 52, height: 20 }, 'its left onto the left, its right where it was');
  const down = snapped({ x: 0, y: 0, width: 50, height: 38 }, { x: 'none', y: 'end' }, [sibling], 5);
  assert.equal(down.box.height, 40);
});

test('the room to the nearest neighbour on each side is said', () => {
  const said = gaps({ x: 200, y: 10, width: 20, height: 20 }, [sibling, { x: 300, y: 5, width: 10, height: 10 }, { x: 205, y: 80, width: 10, height: 10 }]);
  assert.deepEqual(said, [
    { axis: 'x', from: 180, to: 200, at: 20 },
    { axis: 'x', from: 220, to: 300, at: 20 },
    { axis: 'y', from: 30, to: 80, at: 210 },
  ]);
});

test('something dragged among others goes before the first whose middle it has not passed', () => {
  const row = [0, 1, 2].map((n) => ({ x: n * 100, y: 0, width: 80, height: 20 }));
  assert.equal(placeAmong(10, row, 'x', 2), 0);
  assert.equal(placeAmong(150, row, 'x', 0), 1, 'past the second, counted without the first');
  assert.equal(placeAmong(500, row, 'x', 0), 2);
});
