import assert from 'node:assert/strict';
import { test } from 'node:test';
import { says, wordsOf } from './matching.ts';

test('what is typed is looked for word by word, in any case, in one or another of what a line says', () => {
  assert.deepEqual(wordsOf('  Lane   ROUND '), ['lane', 'round']);
  assert.deepEqual(wordsOf('   '), []);
  const round = ['std/lane-round', 'One round of work on a card'];
  for (const typed of ['lane', 'LANE-round', 'round card', 'std/', 'one round of work']) assert.ok(says(wordsOf(typed), round), typed);
  for (const typed of ['board', 'round board', 'lanes']) assert.ok(!says(wordsOf(typed), round), typed);
  assert.ok(says([], round), 'nothing typed matches everything');
  assert.ok(!says(['x'], [null, undefined, '']), 'nothing said matches nothing typed');
});
