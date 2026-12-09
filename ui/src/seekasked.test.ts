import assert from 'node:assert/strict';
import { test } from 'node:test';
import { seekWaits } from './seekasked.ts';

test('an asking for the side panel\'s box is answered once, by the box drawn after it, and a box drawn later takes nothing', () => {
  assert.equal(seekWaits(0, 0), false, 'nothing asked: a box drawn takes no keyboard');
  assert.equal(seekWaits(1, 0), true, 'asked, and not yet answered');
  assert.equal(seekWaits(1, 1), false, 'answered: the panel shown again later takes nothing');
  assert.equal(seekWaits(3, 1), true, 'asked again since');
});
