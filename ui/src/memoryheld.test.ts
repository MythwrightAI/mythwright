import assert from 'node:assert/strict';
import { test } from 'node:test';
import { limitSaid, sized, usedSaid } from './memoryheld.ts';

const GB = 1024 ** 3;

test('bytes are said as a person reads them', () => {
  assert.equal(sized(12 * GB), '12 GB');
  assert.equal(sized(1.5 * GB), '1.5 GB');
  assert.equal(sized(256 * 1024 ** 2), '256 MB');
});

test('a limit says what it is, whether it is the usual, that there is none, and where none can be held', () => {
  const now = { all: 'usual', each: '6 GB', held: { all: 20 * GB, each: 6 * GB }, why: null };
  assert.equal(limitSaid(now, 'all'), '20 GB, the usual on this machine.');
  assert.equal(limitSaid(now, 'each'), '6 GB.');
  assert.equal(limitSaid({ ...now, each: 'none', held: { all: 20 * GB, each: null } }, 'each'), 'No limit.');
  const none = { ...now, held: { all: null, each: null }, why: 'this system has none' };
  assert.equal(limitSaid(none, 'all'), 'Not held here.');
  assert.equal(limitSaid(none, 'each'), 'Not held here; said: 6 GB.');
});

test('what is used is said only where it is known', () => {
  assert.equal(usedSaid({ used: null, machine: 40 * GB }), null);
  assert.equal(usedSaid({ used: 3 * GB, machine: 40 * GB }), "In use now by what the factory started: 3 GB of this machine's 40 GB.");
});
