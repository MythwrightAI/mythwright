import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import type { Item } from './api.ts';
import { laneCards, sortedBy, withLane } from './lanes.ts';
import { goes } from './table.ts';
import type { Field, Row, View } from './table.ts';
import { marks, sought, soughtIn } from './viewfind.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
const FIELDS = [
  field('title', 'text'),
  field('status', 'choice', ['draft', 'ready', 'done']),
  field('labels', 'list'),
  field('assignee', 'actor'),
  field('kind', 'record', ['kinds']),
  field('part_of', 'record', ['board']),
  field('due', 'date'),
  field('priority', 'choice', ['urgent', 'high', 'normal', 'low']),
];

const card = (id: string, more: Partial<Item> & { priority?: string; kind?: string }): Item => ({
  id,
  project: 'shop',
  number: Number(id.split('-')[1]),
  title: more.title ?? id,
  body: more.body ?? '',
  status: more.status ?? 'ready',
  assignee: more.assignee ?? null,
  labels: more.labels ?? [],
  due: more.due ?? null,
  more: { priority: more.priority, kind: more.kind },
  position: more.position ?? 0,
  created_by: 'user:1',
  created: more.created ?? 0,
  updated: 0,
});
const rowOf = (item: Item): Row => ({ id: item.id, number: item.number, data: { title: item.title, status: item.status, labels: item.labels, assignee: item.assignee, due: item.due ?? null, ...item.more }, position: item.position, created: item.created, updated: 0 });

const CARDS = [
  card('shop-1', { title: 'Add a cart', body: 'A basket that keeps what was chosen', labels: ['ui'], assignee: 'agent:ada' }),
  card('shop-2', { title: 'Fix the till', labels: ['ops'], status: 'draft', due: '2026-12-01', priority: 'urgent' }),
  card('shop-3', { title: 'Paint the door', labels: ['ui', 'ops'], kind: 'kinds-1', due: '2026-11-30' }),
  card('shop-14', { title: 'Count the stock' }),
];

test('a card is found by every word typed in its id, title, details, labels or whom it is given to, in any case', () => {
  const found = (typed: string) => soughtIn(CARDS, typed).map((one) => one.id);
  assert.deepEqual(found(''), ['shop-1', 'shop-2', 'shop-3', 'shop-14']);
  assert.deepEqual(found('   '), ['shop-1', 'shop-2', 'shop-3', 'shop-14']);
  assert.deepEqual(found('TILL'), ['shop-2']);
  assert.deepEqual(found('basket'), ['shop-1']);
  assert.deepEqual(found('ops'), ['shop-2', 'shop-3']);
  assert.deepEqual(found('ops door'), ['shop-3']);
  assert.deepEqual(found('shop-1'), ['shop-1', 'shop-14']);
  assert.deepEqual(found('ada'), ['shop-1']);
  assert.deepEqual(found('nothing'), []);
  // Somebody is found by what they are called, as the board knows them.
  assert.equal(sought(CARDS[0]!, ['adaline'], (actor) => (actor === 'agent:ada' ? 'Adaline' : actor)), true);
});

test('the words typed are marked wherever they are on a card, overlapping ones as one', () => {
  assert.deepEqual(marks('Paint the door', []), [{ text: 'Paint the door', marked: false }]);
  assert.deepEqual(marks('Paint the door', ['the']), [
    { text: 'Paint ', marked: false },
    { text: 'the', marked: true },
    { text: ' door', marked: false },
  ]);
  assert.deepEqual(marks('Door to door', ['door']), [
    { text: 'Door', marked: true },
    { text: ' to ', marked: false },
    { text: 'door', marked: true },
  ]);
  assert.deepEqual(marks('shop-14', ['shop', 'op-1']), [
    { text: 'shop-1', marked: true },
    { text: '4', marked: false },
  ]);
  assert.deepEqual(marks('abc', ['zzz']), [{ text: 'abc', marked: false }]);
});

test('a column follows the order of the whole view where its own lane says none, and says its own only where it differs', () => {
  const items = [card('shop-1', { created: 1, position: 2, priority: 'low' }), card('shop-2', { created: 2, position: 1, priority: 'urgent' })];
  const priorities = ['urgent', 'high', 'normal', 'low'];
  const ids = (some: Item[]) => some.map((one) => one.id);
  assert.deepEqual(ids(sortedBy(items, 'placed')), ['shop-2', 'shop-1']);
  assert.deepEqual(ids(laneCards(items, items.map(rowOf), {}, FIELDS, priorities, 'newest')), ['shop-2', 'shop-1']);
  assert.deepEqual(ids(laneCards(items, items.map(rowOf), { sort: 'placed' }, FIELDS, priorities, 'priority')), ['shop-2', 'shop-1']);
  assert.deepEqual(ids(laneCards([...items].reverse(), items.map(rowOf), {}, FIELDS, priorities, 'priority')), ['shop-2', 'shop-1']);
  const view: View = { name: 'board', kind: 'board', by: 'status' };
  assert.deepEqual(withLane(view, 'ready', { sort: 'placed' }, 'newest'), { ready: { sort: 'placed' } });
  assert.equal(withLane(view, 'ready', { sort: 'newest' }, 'newest'), null);
});

test('the order a view is saved with is carried with it however it is laid out, as the columns it comes to, and what it is held to by a day too', () => {
  const view: View = { name: 'board', kind: 'board', by: 'status', sort: 'due', only: { due: ['2026-12-01'] } };
  const carried = goes('table', FIELDS, view);
  assert.deepEqual(carried.sorts, [{ field: 'due', down: false }]);
  assert.equal(carried.sort, null, 'written as the columns it comes to');
  assert.deepEqual(carried.filter, [{ field: 'due', is: 'any', value: ['2026-12-01'] }]);
  assert.equal(goes('board', FIELDS, { ...view, sort: 'placed' }).sorts, null);
  assert.deepEqual(goes('board', FIELDS, { ...view, sorts: [{ field: 'priority', down: true }, { field: 'gone', down: false }] }).sorts, [{ field: 'priority', down: true }], 'a column that is gone is not carried');
});
