import assert from 'node:assert/strict';
import { test } from 'node:test';

import { BOOTING_GOES, BOOTING_GOES_STILL, goesIn } from './booting.ts';

test('a screen goes in as much of its fade as it had come, whole in all of it and never more nor less than none', () => {
  assert.equal(goesIn(1, false), BOOTING_GOES);
  assert.equal(goesIn(1, true), BOOTING_GOES_STILL);
  assert.equal(goesIn(0.5, false), BOOTING_GOES / 2);
  assert.equal(goesIn(0.25, true), BOOTING_GOES_STILL / 4);
  assert.equal(goesIn(1.4, false), BOOTING_GOES);
  assert.equal(goesIn(-1, false), 0);
});
