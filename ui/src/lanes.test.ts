import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import type { Item } from './api.ts';
import { cleared, counted, filterable, filtering, laneCards, laneOf, says, toggled, withLane } from './lanes.ts';
import { buttonSays, changeSays, marked, pauseSays, rereads, ruleUnder } from './rules.ts';
import type { ColumnSaid, RuleSaid } from './rules.ts';
import { goes } from './table.ts';
import type { Field, Row, View } from './table.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
const FIELDS = [field('title', 'text'), field('labels', 'list'), field('assignee', 'actor'), field('kind', 'record', ['kinds']), field('priority', 'choice', ['urgent', 'high', 'normal', 'low'])];

const card = (id: string, more: Partial<Item> & { priority?: string; kind?: string }): Item => ({
  id,
  project: 'shop',
  number: Number(id.split('-')[1]),
  title: more.title ?? id,
  body: more.body ?? '',
  status: 'ready',
  assignee: more.assignee ?? null,
  labels: more.labels ?? [],
  due: more.due ?? null,
  more: { priority: more.priority, kind: more.kind },
  position: more.position ?? 0,
  created_by: 'user:1',
  created: more.created ?? 0,
  updated: 0,
});
const rowOf = (item: Item): Row => ({ id: item.id, number: item.number, data: { title: item.title, labels: item.labels, assignee: item.assignee, ...item.more }, position: item.position, created: item.created, updated: 0 });

const CARDS = [
  card('shop-1', { title: 'Fix the till', labels: ['ui'], position: 1, created: 10, priority: 'low', due: '2026-12-02' }),
  card('shop-2', { title: 'Lay the floor', labels: ['ops'], assignee: 'agent:shop-worker-2', position: 2, created: 30, priority: 'urgent' }),
  card('shop-3', { title: 'Paint the till', body: 'Blue.', labels: ['ui', 'ops'], position: 3, created: 20, due: '2026-12-01', kind: 'shop-kinds-3' }),
];
const ids = (items: Item[]) => items.map((one) => one.id);
const cards = (lane: Parameters<typeof laneCards>[2]) => ids(laneCards(CARDS, CARDS.map(rowOf), lane, FIELDS, ['urgent', 'high', 'normal', 'low']));

test('a column shows its cards as placed until it is held to some or put in another order', () => {
  assert.deepEqual(cards({}), ['shop-1', 'shop-2', 'shop-3']);
  assert.deepEqual(cards({ only: { labels: ['ui'] } }), ['shop-1', 'shop-3']);
  assert.deepEqual(cards({ only: { labels: ['ui'], assignee: ['agent:shop-worker-2'] } }), [], 'each field one of what it names');
  assert.deepEqual(cards({ only: { kind: ['shop-kinds-3'] } }), ['shop-3']);
  assert.deepEqual(cards({ text: 'till' }), ['shop-1', 'shop-3'], 'words in its title');
  assert.deepEqual(cards({ text: 'BLUE' }), ['shop-3'], 'or its details, whatever their capitals');
  assert.deepEqual(cards({ sort: 'newest' }), ['shop-2', 'shop-3', 'shop-1']);
  assert.deepEqual(cards({ sort: 'priority' }), ['shop-2', 'shop-3', 'shop-1'], 'one that says none is normal');
  assert.deepEqual(cards({ sort: 'due' }), ['shop-3', 'shop-1', 'shop-2'], 'one wanted by no day last');
  assert.deepEqual(cards({ only: { labels: ['ui'] }, sort: 'due' }), ['shop-3', 'shop-1']);
});

test('a column held to some says how many of how many, and one that is not says how many', () => {
  assert.equal(counted(3, 12, filtering({ only: { labels: ['ui'] } })), '3 of 12');
  assert.equal(counted(12, 12, filtering({ sort: 'newest' })), '12', 'another order holds it to nothing');
  assert.equal(filtering({ text: '  ' }), false);
  assert.equal(says({ sort: 'newest' }), true);
  assert.equal(says({ sort: 'placed' }), false);
});

test('a lane is kept with the view by its column, and one that says nothing is not kept at all', () => {
  const view: View = { name: 'board', kind: 'board', by: 'status' };
  const held = withLane(view, 'ready', { only: { labels: ['ui'] }, text: ' till ', sort: 'placed' });
  assert.deepEqual(held, { ready: { only: { labels: ['ui'] }, text: 'till' } });
  const both = withLane({ ...view, lanes: held }, 'doing', { sort: 'due' });
  assert.deepEqual(both, { ready: { only: { labels: ['ui'] }, text: 'till' }, doing: { sort: 'due' } });
  assert.deepEqual(withLane({ ...view, lanes: both }, 'ready', cleared(both!.ready!)), { doing: { sort: 'due' } });
  assert.equal(withLane({ ...view, lanes: { doing: { sort: 'due' } } }, 'doing', { sort: 'placed' }), null);
  assert.deepEqual(laneOf({ ...view, lanes: both }, 'doing'), { sort: 'due' });
  assert.deepEqual(laneOf(view, 'done'), {});
  assert.deepEqual(toggled({ only: { labels: ['ui'] } }, 'labels', 'ops', true), { only: { labels: ['ui', 'ops'] } });
  assert.deepEqual(toggled({ only: { labels: ['ui'] } }, 'labels', 'ui', false), { only: null });
});

test('what a column can be held to is what its cards hold in the fields its menu offers, and what it is held to now', () => {
  const offered = filterable(FIELDS, CARDS.map(rowOf), { only: { assignee: ['user:7'] } });
  assert.deepEqual(
    offered.map(({ label, things }) => [label, things]),
    [
      ['Label', ['ops', 'ui']],
      ['Kind', ['shop-kinds-3']],
      ['Assigned to', ['agent:shop-worker-2', 'user:7']],
    ],
  );
});

const rule = (more: Partial<RuleSaid> = {}): RuleSaid => ({ row: 'shop-stages-1', title: 'work', says: 'When a worker is free, conductor moves the next card to Doing and gives it to a worker; on pass, to Review.', waits: [], driven: 'bot', paused: false, gives: 'role', takes: true, ...more });
const column = (rules: RuleSaid[], marked = false): ColumnSaid => ({ column: 'ready', rules, brings: [], marked });

test('a column’s button is marked while a rule of it is paused or it is held to some, and says why', () => {
  assert.equal(marked(column([rule()]), {}), false);
  assert.equal(marked(column([rule({ paused: true })], true), {}), true);
  assert.equal(marked(undefined, { text: 'till' }), true);
  assert.equal(buttonSays('ready', column([rule()]), {}, 3, 3), 'ready: its rules, filter and sort');
  assert.equal(buttonSays('ready', column([rule()], true), { only: { labels: ['ui'] } }, 3, 12), 'ready: its rules, filter and sort (a rule of it is paused; showing 3 of 12 cards)');
  assert.equal(marked(column([rule()]), {}, true), true, 'something holds its cards until it is pressed');
  assert.equal(buttonSays('ready', column([rule()]), {}, 1, 1, true), 'ready: its rules, filter and sort (something holds its cards until it is pressed)');
  assert.equal(changeSays(rule()), 'Change this rule (work)…');
  assert.equal(pauseSays(rule(), 'ready'), 'Pause the rule for Ready (work)');
  assert.equal(pauseSays(rule({ paused: true, title: 'ready' }), 'ready'), 'Resume the rule for Ready');
  assert.equal(ruleUnder(rule({ state: 'Paused: conductor takes no card from Ready until the rule is resumed.', waits: ['2 wait while it is paused'] })), 'Paused: conductor takes no card from Ready until the rule is resumed. · 2 wait while it is paused');
});

test('a board’s rules are read again after its cards, its agents’ turns and its fleet’s tables change, and not after another project’s', () => {
  assert.equal(rereads({ topic: 'board.item.moved', data: { project: 'shop' } }, 'shop'), true);
  assert.equal(rereads({ topic: 'board.item.moved', data: { project: 'cafe' } }, 'shop'), false);
  assert.equal(rereads({ topic: 'record.updated', data: { project: 'shop', collection: 'stages' } }, 'shop'), true);
  assert.equal(rereads({ topic: 'record.updated', data: { project: 'shop', collection: 'notes' } }, 'shop'), false);
  assert.equal(rereads({ topic: 'agent.turn.started', data: { slot: 'shop-worker-1' } }, 'shop'), true);
});

test('what each column of a board shows goes with the board as its view is saved, and with no other layout', () => {
  const lanes = { ready: { only: { labels: ['ui'] } } };
  const board: View = { name: 'board', kind: 'board', by: 'status', lanes };
  const fields = [...FIELDS, field('status', 'choice', ['ready', 'doing'])];
  assert.deepEqual(goes('board', fields, board).lanes, lanes);
  assert.equal('lanes' in goes('table', fields, board), false);
});
