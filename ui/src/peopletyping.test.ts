import assert from 'node:assert/strict';
import { test } from 'node:test';
import { FORGET_AFTER_MS, heardWriting, stillWriting, writingIn } from './peopletyping.ts';

test('a person said to be writing is heard where they write, and nobody else is: not whoever reads, not an agent', () => {
  let now = heardWriting({}, { by: 'user:nell', by_name: 'Nell', channel: 'c1' }, 'user:ada', 1000);
  now = heardWriting(now, { by: 'user:ada', by_name: 'Ada', channel: 'c1' }, 'user:ada', 1000);
  now = heardWriting(now, { by: 'agent:builder', by_name: 'builder', channel: 'c1' }, 'user:ada', 1000);
  now = heardWriting(now, { by: 'user:grace', by_name: 'Grace', channel: 'c1', thread: 'm-1' }, 'user:ada', 1000);
  assert.deepEqual(writingIn(now, 'c1'), ['Nell']);
  assert.deepEqual(writingIn(now, 'c1', 'm-1'), ['Grace']);
  assert.deepEqual(writingIn(now, 'c2'), []);
});

test('somebody is forgotten a moment after they were last said to be writing, or when their message comes', () => {
  const now = heardWriting({}, { by: 'user:nell', by_name: 'Nell', channel: 'c1' }, null, 1000);
  assert.deepEqual(writingIn(stillWriting(now, 1000 + FORGET_AFTER_MS - 1), 'c1'), ['Nell']);
  assert.deepEqual(writingIn(stillWriting(now, 1000 + FORGET_AFTER_MS), 'c1'), []);
  assert.deepEqual(writingIn(stillWriting(now, 1500, { channel: 'c1', by: 'user:nell' }), 'c1'), []);
  assert.equal(stillWriting(now, 1500, { channel: 'c2', by: 'user:nell' }), now, 'what changes nothing is the same');
});
