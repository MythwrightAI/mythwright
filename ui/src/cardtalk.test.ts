import assert from 'node:assert/strict';
import { test } from 'node:test';
import { followLine, stopping, typingOn } from './cardtalk.ts';

test('an agent is writing on a card while it has a turn of that card in hand and on no other', () => {
  const working = {
    helper: { thread: 'card:shop-1', kind: 'message' },
    scout: { thread: 'card:shop-12', kind: 'message' },
    worker: { thread: 'lane:shop-1', kind: 'task' },
    clerk: { thread: 'card:shop-1', kind: 'message' },
  };
  assert.deepEqual(typingOn(working, 'shop-1'), ['clerk', 'helper']);
  assert.deepEqual(typingOn(working, 'shop-2'), []);
});

test('who follows a card is said where somebody does and the board has them follow', () => {
  const talking = { card: 'shop-1', following: ['assistant'], follows: true, done: false };
  assert.equal(followLine(talking), 'assistant follows what is said here and answers without being named.');
  assert.equal(followLine({ ...talking, following: ['a', 'b', 'c'] }), 'a, b and c follow what is said here and answer without being named.');
  assert.match(followLine({ ...talking, done: true }) ?? '', /only where named while the card is finished/);
  assert.equal(followLine({ ...talking, following: [] }), null);
  assert.equal(followLine({ ...talking, follows: false }), null);
  assert.equal(followLine(null), null);
});

test('an agent is told to stop by its name and the word', () => {
  assert.equal(stopping('assistant'), '@assistant stop');
});
