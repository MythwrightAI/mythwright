import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { figuresOf, kindNow } from './metered.ts';

test('a frame is over a table just after the pointer moved over one, at rest after two seconds of nothing, else other', () => {
  assert.equal(kindNow(1000, 900, 900), 'pointer');
  assert.equal(kindNow(1000, 700, 950), 'other');
  assert.equal(kindNow(5000, 0, 2900), 'rest');
  assert.equal(kindNow(5000, 0, 3100), 'other');
});

test("a minute's gaps come to how many, the middle, the 95th of a hundred and the slowest, to a tenth of a ms", () => {
  assert.deepEqual(figuresOf([]), { frames: 0, middle: 0, p95: 0, slowest: 0 });
  const gaps = Array.from({ length: 100 }, (_, at) => (at < 94 ? 16.66 : 50 + at));
  assert.deepEqual(figuresOf(gaps), { frames: 100, middle: 16.7, p95: 145, slowest: 149 });
  assert.deepEqual(figuresOf([33.33]), { frames: 1, middle: 33.3, p95: 33.3, slowest: 33.3 });
});
