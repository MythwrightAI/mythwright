import assert from 'node:assert/strict';
import { test } from 'node:test';
import { closedOf, closedSaid, closingHidden, closingSent } from './closing.ts';

test('why a card was closed is read from the card the board hands out, from what else it keeps, or from a row', () => {
  assert.deepEqual(closedOf({ closed_as: 'not-planned' }), { reason: 'not-planned', of: null });
  assert.deepEqual(closedOf({ closed_as: 'duplicate', duplicate_of: 'shop-1' }), { reason: 'duplicate', of: 'shop-1' });
  assert.deepEqual(closedOf({ more: { closed_as: 'duplicate', duplicate_of: 'shop-1' } }), { reason: 'duplicate', of: 'shop-1' });
  assert.deepEqual(closedOf({ data: { closed_as: 'completed' } }), { reason: 'completed', of: null });
  assert.equal(closedOf({ closed_as: ' ' }), null);
  assert.equal(closedOf({}), null);
});

test("a closed card's face says why it was closed, and an open or completed card says nothing", () => {
  const notPlanned = { reason: 'not-planned', of: null };
  assert.equal(closedSaid(notPlanned, 'done', 'done'), 'Not planned');
  assert.equal(closedSaid({ reason: 'duplicate', of: 'shop-1' }, 'done', 'done'), 'Duplicate of shop-1');
  assert.equal(closedSaid({ reason: 'duplicate', of: null }, 'done', 'done'), 'Duplicate');
  assert.equal(closedSaid({ reason: 'completed', of: null }, 'done', 'done'), null, 'completed is what closing means');
  assert.equal(closedSaid(notPlanned, 'doing', 'done'), null, 'an open card was closed as nothing');
  assert.equal(closedSaid(null, 'done', 'done'), null);
});

test("a card's form asks why it was closed only where it stands in the last column, and sends it only there", () => {
  assert.equal(closingHidden({ name: 'closed_as' }, 'doing', 'done'), true);
  assert.equal(closingHidden({ name: 'duplicate_of' }, 'done', 'done'), false);
  assert.equal(closingHidden({ name: 'closed_as', added: true }, 'doing', 'done'), false, 'a column somebody added under that name is theirs');
  assert.equal(closingHidden({ name: 'release' }, 'doing', 'done'), false);
  const more = { closed_as: 'not-planned', release: 'shop-releases-1' };
  assert.deepEqual(closingSent(more, 'done', 'done'), more);
  assert.deepEqual(closingSent(more, 'doing', 'done'), { release: 'shop-releases-1' }, 'opened in the same save, it is told no reason');
});
