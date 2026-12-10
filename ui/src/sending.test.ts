import assert from 'node:assert/strict';
import { test } from 'node:test';
import { became, keptOf, lastOf, sendingUnder, sentAndRead, stillSending, wordsBack } from './sending.ts';
import type { Read, Sending } from './sending.ts';

const sending = (key: number, more: Partial<Sending> = {}): Sending => ({ key, place: '@-topics-1', parent: null, body: `said ${key}`, by: 'user:ada', who: 'Ada', at: 0, after: 4, id: null, ...more });
const read = (id: number, more: Partial<Read> = {}): Read => ({ id, parent: null, by: 'user:ada', body: `read ${id}`, ...more });

test('a reply on its way is drawn until the replies read hold the number the daemon said it at, and never beside it', () => {
  const all = [sending(1, { id: 7 }), sending(2, { id: 9 }), sending(3, { place: '@-topics-2', id: 7 })];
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
  assert.ok(!became({ ...one, id: 8 }, read(6, { body: 'The quiet one.', parent: 3 })));
  // Where nothing was read there as it was sent, anything said by the same in its words is after it.
  assert.ok(became({ ...one, after: null }, read(1, { body: 'The quiet one.', parent: 3 })));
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

test('the same words sent twice are two on their way, and the first kept is taken for one of them only', () => {
  const all = [sending(1, { body: 'ok' }), sending(2, { body: 'ok' })];
  assert.deepEqual([...keptOf(all, '@-topics-1', [read(6, { body: 'ok' })])], [1]);
  assert.deepEqual(
    stillSending(all, '@-topics-1', [read(6, { body: 'ok' })]).map((one) => one.key),
    [2],
  );
  assert.deepEqual([...keptOf(all, '@-topics-1', [read(6, { body: 'ok' }), read(7, { body: 'ok' })])].sort(), [1, 2]);
});

test('one known by its id keeps what it was kept as, and one not answered yet takes the next kept in its words', () => {
  // The second was answered first: the first, not answered yet, is not taken to be the second's.
  const all = [sending(1, { body: 'ok' }), sending(2, { body: 'ok', id: 8 })];
  assert.deepEqual([...keptOf(all, '@-topics-1', [read(8, { body: 'ok' })])], [2]);
  assert.deepEqual([...keptOf(all, '@-topics-1', [read(7, { body: 'ok' }), read(8, { body: 'ok' })])].sort(), [1, 2]);
});

test("a channel's message on its way is known by its id, which sorts by when it was made", () => {
  const message: Sending<string> = { key: 1, place: 'ch_1', parent: 'msg_0a', body: 'Hello', by: 'user:ada', who: 'Ada', at: 0, after: 'msg_0b', id: null };
  const as = (id: string, more: Partial<Read<string>> = {}): Read<string> => ({ id, parent: 'msg_0a', by: 'user:ada', body: 'Hello', ...more });
  assert.ok(became(message, as('msg_0c')));
  assert.ok(!became(message, as('msg_0a9')), 'made before it was sent');
  assert.ok(!became(message, as('msg_0c', { parent: null })), 'said in the channel, not under the message');
  assert.equal(lastOf(['msg_0b', 'msg_0d', 'msg_0c']), 'msg_0d');
  assert.equal(lastOf([]), null);
  assert.equal(lastOf([3, 9, 4]), 9);
});

test('words refused go back into their box, before whatever was written there since', () => {
  assert.equal(wordsBack('The quiet one.', ''), 'The quiet one.');
  assert.equal(wordsBack('The quiet one.', '  '), 'The quiet one.');
  assert.equal(wordsBack('The quiet one.', 'And another'), 'The quiet one.\n\nAnd another');
});
