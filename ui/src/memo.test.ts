import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differs } from './memo.ts';

test('props differ where a value is another, or one said before is not now; one said as nothing is as one not said', () => {
  const same = () => undefined;
  assert.equal(differs({ a: 1, on: same }, { a: 1, on: same }), false);
  assert.equal(differs({ a: 1 }, { a: 2 }), true);
  assert.equal(differs({ a: 1 }, { a: 1, b: undefined }), false);
  assert.equal(differs({ a: 1, b: 2 }, { a: 1 }), true);
  assert.equal(differs({ on: () => undefined }, { on: () => undefined }), true);
});
