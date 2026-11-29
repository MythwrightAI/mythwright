import { test } from 'node:test';
import assert from 'node:assert/strict';
import { reviewLine, worthSaying } from './cardreview.ts';
import type { CardReview } from './cardreview.ts';

const laid = (cells: CardReview['cells']): CardReview => ({ card: 'shop-1', column: 'review', stage: 'review', cells, says: '' });

test('a card reviewed as every card is says nothing of its review', () => {
  const usual = laid([
    { name: 'seats', value: 1, from: 'default' },
    { name: 'needed', value: 1, from: 'default' },
    { name: 'picks', value: 'first', from: 'default' },
    { name: 'seating', value: 'together', from: 'default' },
    { name: 'decides', value: 'enough', from: 'default' },
  ]);
  assert.equal(worthSaying(usual), false);
  assert.equal(worthSaying(null), false);
});

test('a card with a council of its own says each field and where it came from', () => {
  const own = laid([
    { name: 'seats', value: 3, from: 'card' },
    { name: 'needed', value: 2, from: 'card' },
    { name: 'picks', value: 'first', from: 'default' },
    { name: 'seating', value: 'each', from: 'column' },
    { name: 'decides', value: 'all', from: 'default' },
  ]);
  assert.equal(worthSaying(own), true);
  assert.equal(
    reviewLine(own),
    '3 reviewers (this card) · 2 to approve (this card) · each when ready (column) · decided when all have reviewed',
  );
  const one = laid([{ name: 'seats', value: 1, from: 'column' }]);
  assert.equal(reviewLine(one), '1 reviewer (column)');
});
