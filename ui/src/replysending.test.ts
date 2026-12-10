import assert from 'node:assert/strict';
import { test } from 'node:test';
import { became, sendingUnder, sentAndRead, stillSending } from './replysending.ts';
import type { Read, Sending } from './replysending.ts';

const sending = (key: number, more: Partial<Sending> = {}): Sending => ({ key, topic: '@-topics-1', parent: null, body: `said ${key}`, by: 'user:ada', who: 'Ada', after: 4, seq: null, ...more });
const read = (seq: number, more: Partial<Read> = {}): Read => ({ seq, parent: null, by: 'user:ada', body: `read ${seq}`, ...more });

test('a reply on its way is drawn until the replies read hold the number the daemon said it at, and never beside it', () => {
  const all = [sending(1, { seq: 7 }), sending(2, { seq: 9 }), sending(3, { topic: '@-topics-2', seq: 7 })];
  const replies = [read(5), read(7)];
  assert.deepEqual(
    stillSending(all, '@-topics-1', replies).map((one) => one.key),
    [2],
  );
  assert.deepEqual(
    sentAndRead(all, '@-topics-1', replies).map((one) => one.key),
    [1],
  );
});

test('before the daemon answers, a reply on its way is the one said after it was posted, by the same, under the same, in its words', () => {
  const one = sending(1, { body: 'The quiet one.', parent: 3 });
  assert.ok(became(one, read(6, { body: 'The quiet one.', parent: 3 })));
  assert.ok(!became(one, read(4, { body: 'The quiet one.', parent: 3 })), 'said before it was posted');
  assert.ok(!became(one, read(6, { body: 'The quiet one.', parent: null })), 'under another');
  assert.ok(!became(one, read(6, { body: 'The quiet one.', parent: 3, by: 'user:grace' })), 'said by somebody else');
  assert.ok(!became(one, read(6, { body: 'The loud one.', parent: 3 })), 'other words');
  // Once the daemon has answered, its number alone says which it is.
  assert.ok(!became({ ...one, seq: 8 }, read(6, { body: 'The quiet one.', parent: 3 })));
});

test('a reply on its way lands under the reply it answers, or at the top where that one is not listed', () => {
  const all = [sending(1), sending(2, { parent: 5 }), sending(3, { parent: 6 })];
  const listed = new Set([5]);
  assert.deepEqual(
    sendingUnder(all, null, listed).map((one) => one.key),
    [1, 3],
  );
  assert.deepEqual(
    sendingUnder(all, 5, listed).map((one) => one.key),
    [2],
  );
});
