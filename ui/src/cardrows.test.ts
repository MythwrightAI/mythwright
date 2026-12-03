import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cardFields, cardRows, didFields, didRows, inColumn } from './cardrows.ts';
import type { CardTimes } from './cardtimes.ts';
import { filtered } from './filtering.ts';
import { sorted } from './table.ts';

const H = 3_600_000;
const columns = ['backlog', 'doing', 'review', 'done'];
const day = (ms: number) => `2026-12-0${1 + Math.floor(ms / (24 * H))}`;
const reader = { now: 0, zone: 'UTC', me: null };

const cards: CardTimes[] = [
  { card: 'shop-1', number: 1, title: 'Cart', status: 'done', came: 'done', whole: true, added: 0, done: 30 * H, spent: [{ column: 'backlog', ms: 2 * H }, { column: 'doing', ms: 20 * H }, { column: 'review', ms: 8 * H }], since: 30 * H, back: 1, reached: 1, rounds: 2, worked: ['ann'], labels: ['ui'] },
  { card: 'shop-2', number: 2, title: 'Pay', status: 'doing', came: 'on', whole: true, added: 24 * H, done: null, spent: [{ column: 'backlog', ms: H }], since: 25 * H, back: 0, reached: 0, rounds: 1, worked: ['bo'], labels: [] },
  { card: 'shop-3', number: 3, title: '', status: 'backlog', came: 'unread' },
];

test('a board gives the list a column a time in each column but the last, typed as lengths, beside the card, its days and who worked it', () => {
  const fields = cardFields(columns);
  assert.deepEqual(
    fields.map((one) => [one.name, one.kind, one.label_chosen]),
    [
      ['title', 'text', 'Card'],
      ['card', 'text', 'Id'],
      ['status', 'choice', 'Column'],
      ['added', 'date', 'Added'],
      ['done', 'date', 'Done'],
      ['all', 'duration', 'In all'],
      ['in-backlog', 'duration', 'Backlog'],
      ['in-doing', 'duration', 'Doing'],
      ['in-review', 'duration', 'Review'],
      ['back', 'number', 'Sent back'],
      ['rounds', 'number', 'Rounds'],
      ['worked', 'list', 'Worked by'],
      ['labels', 'list', 'Labels'],
      ['reached', 'list', 'Columns reached'],
    ],
  );
  assert.deepEqual(fields.find((one) => one.name === 'status')?.of, ['Backlog', 'Doing', 'Review', 'Done']);
});

test('a card is a row of its times: each column it stayed in, the one it is in so far, and nothing where its history says nothing', () => {
  const rows = cardRows(cards, columns, 27 * H, day);
  assert.deepEqual(rows[0]!.data, {
    title: 'Cart', card: 'shop-1', status: 'Done', added: '2026-12-01', done: '2026-12-02', all: 30 * H, back: 1, rounds: 2, worked: ['ann'], labels: ['ui'],
    reached: ['Backlog', 'Doing', 'Review', 'Done'], [inColumn('backlog')]: 2 * H, [inColumn('doing')]: 20 * H, [inColumn('review')]: 8 * H,
  });
  assert.deepEqual([rows[1]!.data.done, rows[1]!.data.all, rows[1]!.data[inColumn('doing')], rows[1]!.data.reached], [null, 3 * H, 2 * H, ['Backlog', 'Doing']]);
  assert.deepEqual([rows[2]!.data.title, rows[2]!.data.all, rows[2]!.data.back, rows[2]!.data.reached], ['shop-3', null, null, ['Backlog']]);
  assert.deepEqual(rows.map((one) => one.id), ['shop-1', 'shop-2', 'shop-3']);
});

test('the rows sort by a length as lengths and filter by one as people write it, by the columns reached, who worked them and whether they are done', () => {
  const fields = cardFields(columns);
  const rows = cardRows(cards, columns, 27 * H, day);
  assert.deepEqual(sorted(rows, fields, [{ field: 'all', down: true }]).map((one) => one.id), ['shop-1', 'shop-2', 'shop-3']);
  assert.deepEqual(sorted(rows, fields, [{ field: inColumn('doing'), down: false }]).map((one) => one.id), ['shop-2', 'shop-1', 'shop-3']);
  const held = (field: string, is: string, value?: unknown) => filtered(rows, [{ field, is, value }], fields, reader).map((one) => one.id);
  assert.deepEqual(held('all', 'gt', '1d'), ['shop-1']);
  assert.deepEqual(held(inColumn('doing'), 'le', '2h 30m'), ['shop-2']);
  assert.deepEqual(held('reached', 'any', ['Review']), ['shop-1']);
  assert.deepEqual(held('worked', 'any', ['bo']), ['shop-2']);
  assert.deepEqual(held('labels', 'any', ['ui']), ['shop-1']);
  assert.deepEqual(held('done', 'empty'), ['shop-2', 'shop-3']);
  assert.deepEqual(held('added', 'on_or_after', '2026-12-02'), ['shop-2']);
});

test('who did what is a row somebody, Finished only of a board', () => {
  const counted = [{ actor: 'user:a', who: 'Ann', made: 2, moved: 1, finished: 1, changed: 3, commented: 0, lines: 7, last: 0 }];
  assert.deepEqual(didFields(false).map((one) => one.name), ['who', 'made', 'moved', 'changed', 'commented', 'lines']);
  assert.equal(didFields(true)[3]!.name, 'finished');
  assert.deepEqual(didRows(counted, false)[0]!.data, { who: 'user:a', made: 2, moved: 1, changed: 3, commented: 0, lines: 7 });
  assert.equal(didRows(counted, true)[0]!.data.finished, 1);
});
