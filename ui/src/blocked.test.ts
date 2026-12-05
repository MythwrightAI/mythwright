import assert from 'node:assert/strict';
import { test } from 'node:test';
import { beginning, begunSaid, blockersOf, blockersSaid, dependsOf, namedIn } from './blocked.ts';
import type { Blocker } from './blocked.ts';

const board = [
  { name: 'after', depends: true, reverse: 'blocking' },
  { name: 'blocking', reverse: 'after' },
  { name: 'fixes' },
];
const cards: Record<string, { title: string; column: string }> = {
  'shop-1': { title: 'Lay the floor', column: 'doing' },
  'shop-2': { title: 'Paint the walls', column: 'done' },
};

test('a table has dependencies where a field that waits on rows names its reverse, with what a blocked start does', () => {
  assert.deepEqual(dependsOf(board), { by: 'after', blocking: 'blocking', start: 'allow' });
  assert.equal(dependsOf([{ ...board[0]!, blocked_start: 'refuse' }])?.start, 'refuse');
  assert.equal(dependsOf([{ ...board[0]!, blocked_start: 'nonsense' }])?.start, 'allow');
  assert.equal(dependsOf([{ name: 'after' }, { name: 'fixes', reverse: 'x' }]), null);
});

test('what a cell names is a list of ids, one id, or none', () => {
  assert.deepEqual(namedIn(['a', '', 3, 'b']), ['a', 'b']);
  assert.deepEqual(namedIn('a'), ['a']);
  assert.deepEqual(namedIn(null), []);
});

test('a card is blocked by what it waits on that is not done, and one not known blocks nothing', () => {
  const depends = dependsOf(board);
  const blockers = blockersOf({ after: ['shop-1', 'shop-2', 'shop-9'] }, depends, (id) => cards[id], 'done');
  assert.deepEqual(blockers, [{ id: 'shop-1', title: 'Lay the floor', column: 'doing' }]);
  assert.deepEqual(blockersOf({ after: ['shop-1'] }, null, (id) => cards[id], 'done'), []);
  assert.equal(blockersSaid(blockers), 'shop-1 Lay the floor (doing)');
  assert.equal(begunSaid('shop-3', blockers), 'shop-3 was moved to doing while it waits on shop-1 Lay the floor (doing), not done yet.');
});

test('moving a blocked card to doing asks first only where the board says so, and tells after where it allows it', () => {
  const blockers: Blocker[] = [{ id: 'shop-1', title: 'Lay the floor', column: 'ready' }];
  const as = (start: string) => dependsOf([{ ...board[0]!, blocked_start: start }]);
  const cases: [string, string, string, Blocker[], string][] = [
    ['allow', 'ready', 'doing', blockers, 'tell'],
    ['warn', 'ready', 'doing', blockers, 'ask'],
    ['refuse', 'ready', 'doing', blockers, 'go'],
    ['warn', 'ready', 'review', blockers, 'go'],
    ['warn', 'doing', 'doing', blockers, 'go'],
    ['warn', 'ready', 'doing', [], 'go'],
  ];
  for (const [start, from, to, blocked, comes] of cases) assert.equal(beginning(as(start), from, to, blocked), comes, `${start} ${from} to ${to}`);
  assert.equal(beginning(null, 'ready', 'doing', blockers), 'go');
});
