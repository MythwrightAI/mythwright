import assert from 'node:assert/strict';
import { test } from 'node:test';
import { inPixels } from './pixels.ts';

test('a number given as a length is in pixels, and one that is no length is as given', () => {
  assert.deepEqual(inPixels({ width: 178, top: 0, opacity: 0.5, zIndex: 3, flexGrow: 1, lineHeight: 1.4, left: '10%' }), {
    width: '178px',
    top: '0px',
    opacity: 0.5,
    zIndex: 3,
    flexGrow: 1,
    lineHeight: 1.4,
    left: '10%',
  });
});

test('a style with no number in it is itself, and one with one is a copy, the one given unchanged', () => {
  const words = { width: '3em' };
  assert.equal(inPixels(words), words);
  const given = { width: 4 };
  assert.notEqual(inPixels(given), given);
  assert.deepEqual(given, { width: 4 });
});
