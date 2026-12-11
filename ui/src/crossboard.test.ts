import assert from 'node:assert/strict';
import { test } from 'node:test';
import { blockersOf, dependsOf } from './blocked.ts';
import { HIDDEN_CARD, acrossKnown, acrossSaid, freedOf } from './crossboard.ts';

const board = [
  { name: 'after', depends: true, reverse: 'blocking' },
  { name: 'blocking', reverse: 'after' },
];
const across = {
  waits_on: [
    { id: 'office-1', project: 'office', title: 'Sign the contract', status: 'review', done: false },
    { id: 'office-2', project: 'office', title: 'Count the money', status: 'shipped', done: true },
    { id: 'hr-3', hidden: true },
  ],
  blocking: [{ hidden: true }],
};

test('a card of another board is said by its title with its project beside it, and one kept from whoever reads as only that', () => {
  assert.deepEqual(acrossSaid(across.waits_on[0]!), { words: 'Sign the contract', beside: 'office' });
  assert.deepEqual(acrossSaid(across.waits_on[2]!), { words: HIDDEN_CARD, beside: '' });
  assert.deepEqual(acrossSaid(across.blocking[0]!), { words: HIDDEN_CARD, beside: '' });
});

test('a card of another board blocks until it is done in its own board, whatever this board calls done, and one kept from whoever reads is not listed', () => {
  const more = { after: ['shop-1', 'office-1', 'office-2', 'hr-3'] };
  const known = (id: string) => (id === 'shop-1' ? { title: 'Lay the floor', column: 'done' } : acrossKnown(across, id));
  const blockers = blockersOf(more, dependsOf(board), known, 'done');
  assert.deepEqual(blockers, [{ id: 'office-1', title: 'Sign the contract (office)', column: 'review' }]);
});

test('what becomes of a card freed is the board’s, staying where nothing says', () => {
  assert.equal(freedOf({ freed: { to: 'ready' } }), 'ready');
  assert.equal(freedOf({}), 'stays');
  assert.equal(freedOf(undefined), 'stays');
});
