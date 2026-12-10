import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { HistoryLine, Message } from './api.ts';
import { asComments, isSending, readOfComments, withComing } from './commentsending.ts';
import type { Carried } from './commentsending.ts';
import type { Comment } from './journey.ts';
import { asMessage, isSendingMessage, keyOfSending, readOfMessages, withMessagesComing } from './messagesending.ts';
import type { Carried as MessageCarried } from './messagesending.ts';
import type { Sending } from './sending.ts';
import { threadsOf } from './threads.ts';

const said = (seq: number, words: string, parent?: number): Comment => {
  const line: HistoryLine = { seq, ts: seq, topic: 'record.commented', actor: 'user:ada', who: 'Ada', said: '', data: parent === undefined ? { body: words } : { body: words, parent } };
  return { line, said: { who: 'Ada', words, asks: false, answers: false, public: false, ...(parent === undefined ? {} : { parent }) } };
};
const onWay = (key: number, body: string, parent: number | null = null, more: Partial<Sending<number, Carried>> = {}): Sending<number, Carried> => ({ key, place: 'shop-1', parent, body, by: 'user:ada', who: 'Ada', at: 1000, after: 9, id: null, ...more });

test('a comment read is told apart by its number, what it answers, who said it and its words', () => {
  assert.deepEqual(readOfComments([said(4, 'First.'), said(6, 'Agreed.', 4)]), [
    { id: 4, parent: null, by: 'user:ada', body: 'First.' },
    { id: 6, parent: 4, by: 'user:ada', body: 'Agreed.' },
  ]);
});

test('a comment on its way is drawn as one said by whoever sends it, marked so, by a number no line has', () => {
  const [one] = asComments([onWay(3, 'Ship it.', 4, { with: { public: true } })]);
  assert.ok(one && isSending(one));
  assert.equal(one.line.seq, -3);
  assert.equal(one.said.words, 'Ship it.');
  assert.equal(one.said.public, true);
  assert.equal(one.said.parent, 4);
  assert.ok(!isSending(said(4, 'First.')));
});

test('a comment on its way lands last in the thread of what it answers, or as a thread of its own after the rest', () => {
  const threads = threadsOf([said(4, 'First.'), said(6, 'Agreed.', 4), said(8, 'Second.')]);
  const coming = asComments([onWay(1, 'New.'), onWay(2, 'Me too.', 6), onWay(3, 'Lost.', 5)]);
  const drawn = withComing(threads, coming);
  assert.deepEqual(
    drawn.map((thread) => [thread.top.line.seq, ...thread.replies.map((one) => one.line.seq)]),
    [[4, 6, -2], [8], [-1], [-3]],
  );
  // What was read is not changed by what is drawn over it.
  assert.equal(threads[0]!.replies.length, 1);
});

test('a message on its way is drawn after those read where it lands, said by whoever sends it, and is told apart', () => {
  const read: Message[] = [{ id: 'msg_01', channel: 'ch_1', author: 'user:ada', author_name: 'Ada', body: 'Hello', reply_to: null, thread: null, created: 1 }];
  const coming: Sending<string, MessageCarried>[] = [
    { key: 1, place: 'ch_1', parent: null, body: 'Next', by: 'user:ada', who: 'Ada', at: 5, after: 'msg_01', id: null, with: { attachments: [], mark: 'plan' } },
    { key: 2, place: 'ch_1', parent: 'msg_01', body: 'Under it', by: 'user:ada', who: 'Ada', at: 6, after: null, id: null },
  ];
  const channel = withMessagesComing(read, coming, null);
  assert.deepEqual(
    channel.map((one) => [one.body, isSendingMessage(one)]),
    [
      ['Hello', false],
      ['Next', true],
    ],
  );
  assert.equal(channel[1]!.mark, 'plan');
  assert.equal(keyOfSending(channel[1]!), '1');
  assert.deepEqual(
    withMessagesComing([], coming, 'msg_01').map((one) => one.body),
    ['Under it'],
  );
  assert.equal(asMessage(coming[1]!).thread, 'msg_01');
  assert.deepEqual(readOfMessages([{ ...read[0]!, thread: 'msg_00' }]), [{ id: 'msg_01', parent: 'msg_00', by: 'user:ada', body: 'Hello' }]);
});
