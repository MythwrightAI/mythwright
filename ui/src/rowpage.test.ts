import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hasPage, pagedOf, rowTitle } from './rowpage.ts';

const table = (more: Record<string, unknown> = {}) => ({ name: 'notes', store: 'local', fields: [{ name: 'title' }], ...more });

test('every row of a table the factory keeps has a page, written by whoever writes the row', () => {
  assert.equal(pagedOf(table()), 'written');
  assert.equal(pagedOf(table({ by_hand: true })), 'written');
  assert.equal(hasPage(table()), true);
});

test('a row of a table only what keeps it writes has a page that is read only', () => {
  assert.equal(pagedOf(table({ by_hand: false })), 'kept');
  assert.equal(pagedOf(table({ by_hand_chosen: false })), 'kept');
  assert.equal(hasPage(table({ by_hand: false })), true);
});

test('a card, a page of a wiki, a document, a mockup, and a table that says what page is itself are pages already', () => {
  for (const one of [table({ name: 'board' }), table({ model: 'topic' }), table({ store: 'documents' }), table({ store: 'mockups' }), table({ fields: [{ name: 'page' }] })]) {
    assert.equal(pagedOf(one), 'own', JSON.stringify(one));
    assert.equal(hasPage(one), false);
  }
});

test('a table whose rows are kept outside the factory has nowhere to keep a page', () => {
  assert.equal(pagedOf(table({ store: 'files' })), 'outside');
  assert.equal(pagedOf(table({ store: 'service' })), 'outside');
});

test('a row is called by its title, or by its id where it has none', () => {
  assert.equal(rowTitle(' Nephilim ', 'x-1'), 'Nephilim');
  assert.equal(rowTitle('', 'x-1'), 'x-1');
  assert.equal(rowTitle(3, 'x-1'), 'x-1');
});
