import assert from 'node:assert/strict';
import { test } from 'node:test';
import { adding, askedFor, idsTyped, moved, offered, offering, offerSaid, PICKING, removing } from './linkpick.ts';
import type { Field, Row } from './table.ts';

const fields: Field[] = [{ name: 'title', kind: 'text', of: [], required: true }];
const card = (number: number, title: string): Row => ({ id: `shop-${number}`, number, data: { title }, position: number, created: 0, updated: 0 });

test('before anything is typed the picker asks for the last edited rows, a few beyond those it will not offer', () => {
  assert.deepEqual(askedFor('', 0), { sort: { field: 'edited', down: true }, limit: PICKING.recent + 1 });
  assert.deepEqual(askedFor('  ', 3), { sort: { field: 'edited', down: true }, limit: PICKING.recent + 4 });
  assert.equal(offering(''), PICKING.recent);
});

test('what is typed is searched for as the table searches, held to what a search offers', () => {
  assert.deepEqual(askedFor(' the till ', 2), { find: 'the till', limit: PICKING.found + 3 });
  assert.equal(offering('till'), PICKING.found);
  // How many are offered is the settings', not fixed.
  assert.deepEqual(askedFor('till', 0, { recent: 2, found: 20 }), { find: 'till', limit: 21 });
  assert.equal(askedFor('till', 500).limit, 200, 'never more than one window holds');
});

test('a word typed may be an id, and a number the number of a row among the ids seen', () => {
  assert.deepEqual(idsTyped('shop-12', []), ['shop-12']);
  assert.deepEqual(idsTyped('12', ['shop-3', 'shop-40']), ['12', 'shop-12']);
  assert.deepEqual(idsTyped('#7', ['shop-sprints-1']), ['#7', 'shop-sprints-7']);
  assert.deepEqual(idsTyped('012', ['shop-3']), ['012', 'shop-12']);
  assert.deepEqual(idsTyped('the till', ['shop-3']), [], 'several words are no id');
  assert.deepEqual(idsTyped('', ['shop-3']), []);
});

test('what is offered is the row found by id first, then those found, each once, none linked already nor the row itself', () => {
  const found = [card(1, 'Basket'), card(2, 'Checkout'), card(3, 'Till'), card(4, 'Shelves')];
  assert.deepEqual(
    offered([card(3, 'Till')], found, ['shop-1'], 'shop-2', fields, 5).map((one) => one.id),
    ['shop-3', 'shop-4'],
  );
  assert.deepEqual(offered([], found, [], undefined, fields, 2), [
    { id: 'shop-1', words: 'Basket' },
    { id: 'shop-2', words: 'Checkout' },
  ]);
});

test('the mark goes round what is offered, and stays at the top when nothing is', () => {
  assert.equal(moved(0, 1, 3), 1);
  assert.equal(moved(2, 1, 3), 0);
  assert.equal(moved(0, -1, 3), 2);
  assert.equal(moved(0, 1, 0), 0);
});

test('a row added goes at the end of several and in place of the one, and is removed alone', () => {
  assert.deepEqual(adding(['shop-1'], 'shop-2', true), ['shop-1', 'shop-2']);
  assert.deepEqual(adding(['shop-1'], 'shop-1', true), ['shop-1']);
  assert.deepEqual(adding(['shop-1'], 'shop-2', false), ['shop-2']);
  assert.deepEqual(removing(['shop-1', 'shop-2'], 'shop-1'), ['shop-2']);
});

test('the picker says what it offers: the recently edited, what was found, or that nothing is', () => {
  assert.equal(offerSaid('', 0, true, 'cards'), 'Looking…');
  assert.equal(offerSaid('till', 5, true, 'cards'), 'Looking…', 'what is offered is of words typed before');
  assert.equal(offerSaid('', 3, false, 'cards'), 'Recently edited');
  assert.equal(offerSaid('', 0, false, 'cards'), 'No cards yet');
  assert.equal(offerSaid('till', 1, false, 'cards'), 'Found');
  assert.equal(offerSaid('till', 0, false, 'cards'), 'Nothing found');
});
