import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { HistoryLine } from './api.ts';
import { comments } from './journey.ts';
import { SHOWN, folded, moreCalled, parentOf, replyCalled, threadsOf } from './threads.ts';

const line = (seq: number, body: string, parent?: unknown): HistoryLine => ({
  seq,
  ts: 0,
  topic: 'record.commented',
  actor: 'user:ada',
  who: 'Ada',
  said: `Ada said: ${body}`,
  data: { id: 'shop-1', body, ...(parent === undefined ? {} : { parent }) },
});
const bodies = (said: { said: { words: string } }[]) => said.map((one) => one.said.words);

test('a reply is under the comment its chain begins with, oldest first, and a comment that answers nothing begins a thread', () => {
  const lines = [line(1, 'Blue or green?'), line(2, 'Late.'), line(3, 'Blue.', 1), line(4, 'Why?', 3), line(5, 'A week.', 2), line(6, 'Green.', 1)];
  const threads = threadsOf(comments(lines));
  assert.deepEqual(
    threads.map((thread) => [thread.top.said.words, bodies(thread.replies)]),
    [
      ['Blue or green?', ['Blue.', 'Why?', 'Green.']],
      ['Late.', ['A week.']],
    ],
  );
});

test('a reply answering nothing said there before it begins a thread of its own', () => {
  const lines = [line(1, 'One.'), line(2, 'Lost.', 99), line(3, 'A.', 4), line(4, 'B.', 3)];
  assert.deepEqual(
    threadsOf(comments(lines)).map((thread) => [thread.top.said.words, bodies(thread.replies)]),
    [
      ['One.', []],
      ['Lost.', []],
      ['A.', ['B.']],
    ],
  );
});

test('what a reply answers is a number and nothing else', () => {
  assert.equal(parentOf(line(2, 'x', 1)), 1);
  for (const other of ['1', null, undefined, Number.NaN]) assert.equal(parentOf(line(2, 'x', other)), null, String(other));
});

test('past three a thread folds its earlier replies, unless it is unfolded or the one marked is among them', () => {
  const replies = comments([2, 3, 4, 5, 6, 7, 8].map((seq) => line(seq, `r${seq}`, 1)));
  assert.equal(SHOWN, 3);
  const shut = folded(replies, false);
  assert.deepEqual([shut.hidden, bodies(shut.shown)], [4, ['r6', 'r7', 'r8']]);
  assert.equal(moreCalled(shut.hidden), '4 more replies');
  assert.equal(moreCalled(1), '1 more reply');
  assert.deepEqual(folded(replies, true).shown.length, 7);
  assert.deepEqual(folded(replies, false, 3).hidden, 0, 'opened at a folded reply, it is unfolded');
  assert.deepEqual(folded(replies, false, 7).hidden, 4, 'one already shown leaves it folded');
  assert.deepEqual(folded(replies.slice(0, 3), false).hidden, 0, 'three are all shown');
});

test('a reply box is called by whom it answers', () => {
  assert.equal(replyCalled('Ada'), 'Reply to Ada');
  assert.equal(replyCalled(''), 'Reply');
});
