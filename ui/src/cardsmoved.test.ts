import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Moves, movedTo } from './cardsmoved.ts';

const card = (id: string, status: string, position: number) => ({ id, status, position });
const where = (items: { id: string; status: string; position: number }[]) =>
  Object.fromEntries([...new Set(items.map((item) => item.status))].map((status) => [status, items.filter((item) => item.status === status).sort((a, b) => a.position - b.position).map((item) => item.id)]));

test('a card that went to another column is put at its foot', () => {
  const items = [card('a', 'backlog', 1), card('b', 'ready', 4), card('c', 'ready', 2)];
  assert.deepEqual(where(movedTo(items, 'a', 'ready')), { ready: ['c', 'b', 'a'] });
  assert.deepEqual(where(movedTo(items, 'a', 'doing')), { doing: ['a'], ready: ['c', 'b'] }, 'into a column with nothing in it');
});

test('a card already in the column it went to stays where it is, and one not on the board is nothing', () => {
  const items = [card('a', 'ready', 1), card('b', 'ready', 2)];
  // The word that a card let go by hand moved comes after it was drawn where it was let go.
  assert.equal(movedTo(items, 'a', 'ready'), items);
  assert.equal(movedTo(items, 'z', 'doing'), items);
});

test('a card moved twice in a moment is drawn where each word puts it, in turn', () => {
  const items = [card('a', 'backlog', 1)];
  const first = movedTo(items, 'a', 'ready');
  assert.deepEqual(where(first), { ready: ['a'] });
  assert.deepEqual(where(movedTo(first, 'a', 'doing')), { doing: ['a'] });
});

test('a reading asked before a word that came since leaves the card where the word put it; one asked after it is as it says', () => {
  const moves = new Moves();
  const before = moves.asked();
  moves.took('a', 'doing');
  const after = moves.asked();
  // Read while the card was still in Ready, and back once it was drawn in Doing.
  assert.deepEqual(where(moves.over([card('a', 'ready', 1)], before)), { doing: ['a'] });
  assert.deepEqual(where(moves.over([card('a', 'doing', 3)], after)), { doing: ['a'] });
  // The word is the reading's from then on: a later reading is taken as it says.
  assert.deepEqual(where(moves.over([card('a', 'review', 1)], before)), { review: ['a'] });
});
