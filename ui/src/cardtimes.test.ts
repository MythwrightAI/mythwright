import assert from 'node:assert/strict';
import { test } from 'node:test';
import { barsOf, inColumn, inColumns, summary, took, tookAll } from './cardtimes.ts';
import type { Times } from './cardtimes.ts';

const H = 3_600_000;
const day = (ms: number) => `day ${Math.floor(ms / (24 * H))}`;
const columns = ['backlog', 'ready', 'doing', 'review', 'done'];
const done: Times = {
  came: 'done',
  whole: true,
  added: 0,
  done: 26 * H,
  spent: [
    { column: 'backlog', ms: 2 * H },
    { column: 'ready', ms: 0 },
    { column: 'doing', ms: 20 * H },
    { column: 'review', ms: 4 * H },
  ],
  since: 26 * H,
  back: 1,
  reached: 1,
  rounds: 2,
  worked: ['shop-worker-1', 'shop-reviewer-1'],
};

test('a length of time is said in days and hours, hours and minutes, or minutes', () => {
  assert.deepEqual([took(30_000), took(5 * 60_000), took(H + 5 * 60_000), took(26 * H), took(-1)], ['<1m', '5m', '1h 05m', '1d 2h', '-']);
});

test('each column it was in, the last not counted once it is done, none it never stayed in', () => {
  assert.deepEqual(
    inColumns(done, columns, 'done', 99 * H).map((one) => [one.column, took(one.ms), one.here]),
    [
      ['backlog', '2h 00m', false],
      ['doing', '20h 00m', false],
      ['review', '4h 00m', false],
    ],
  );
});

test('a card not done counts the column it is in so far, marked as where it is', () => {
  const on: Times = { came: 'on', whole: true, added: 0, done: null, spent: [{ column: 'backlog', ms: H }], since: H, back: 0, reached: 0, rounds: 1, worked: [] };
  const read = inColumns(on, columns, 'doing', 3 * H);
  assert.deepEqual(read.map((one) => [one.column, one.ms, one.here]), [
    ['backlog', H, false],
    ['doing', 2 * H, true],
  ]);
  assert.equal(tookAll(on, 3 * H), 3 * H);
  assert.deepEqual(summary(on, 3 * H, day), ['Added day 0 · 3h 00m so far', 'never sent back · 1 round']);
});

test('what its times come to in words: added, done, in all, sent back, rounds, who worked it', () => {
  assert.equal(tookAll(done, 99 * H), 26 * H);
  assert.deepEqual(summary(done, 99 * H, day), ['Added day 0, done day 1 · 1d 2h in all', 'sent back once · 2 rounds', 'Worked by shop-worker-1, shop-reviewer-1']);
  assert.deepEqual(summary({ ...done, whole: false, back: 3, reached: 2 }, 0, day).slice(0, 2), ['First moved day 0, done day 1 · 1d 2h in all', 'sent back 3 times · 2 rounds · done 2 times']);
  assert.deepEqual(summary({ came: 'unread' }, 0, day), ['Its history says nothing of where it was.']);
});

test('each column has a bar as long as its time against the longest, a sliver at least for any time, none for none', () => {
  assert.deepEqual(barsOf([{ ms: 2 * H }, { ms: H }, { ms: 0 }]), [1, 0.5, 0]);
  assert.deepEqual(barsOf([{ ms: 1000 * H }, { ms: 1 }]), [1, 0.02], 'a moment is still seen');
  assert.deepEqual(barsOf([{ ms: 0 }, { ms: 0 }]), [0, 0]);
  assert.deepEqual(barsOf([]), []);
});

test('how long in a column on the card is said to the second or millisecond under a minute, as its path says it', () => {
  assert.deepEqual([inColumn(113), inColumn(4_200), inColumn(59_999), inColumn(60_000), inColumn(2 * H)], ['113ms', '4.2s', '60s', '1m', '2h 00m']);
});
