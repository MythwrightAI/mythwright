import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fitWay } from './fitted.ts';

test('words that only got longer are fitted by what they take, and anything else lets the height go first', () => {
  assert.equal(fitWay(5, 4), 'grown');
  assert.equal(fitWay(60, 0), 'grown');
  // Taken out, or as long as before (put in over as much as was chosen), or never fitted yet.
  assert.equal(fitWay(3, 4), 'anew');
  assert.equal(fitWay(4, 4), 'anew');
  assert.equal(fitWay(4, -1), 'anew');
  assert.equal(fitWay(0, -1), 'anew');
});
