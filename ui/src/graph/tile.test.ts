import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { says } from './tile.ts';

test('what a step says of itself is said as far as its first full stop', () => {
  assert.equal(says('Who is in the fleet. A row is so many agents of one role.'), 'Who is in the fleet.');
  assert.equal(says('Said once.'), 'Said once.');
  assert.equal(says('Keeps v1.2 of the thing running'), 'Keeps v1.2 of the thing running');
  assert.equal(says('  Laid out\n  over two lines. And more.'), 'Laid out over two lines.');
  assert.equal(says(null), '');
  assert.equal(says('   '), '');
});

test('what a step says of itself is cut by one rule, here and where the daemon says a blueprint in words', () => {
  // The table the daemon's own rule is held to (`blueprint::summary::says`): a case added there is a case here.
  const cases = JSON.parse(readFileSync(new URL('./says.json', import.meta.url), 'utf8')) as [string, string][];
  assert.ok(cases.length >= 12, 'the table was found');
  for (const [description, said] of cases) assert.equal(says(description), said, JSON.stringify(description));
});
