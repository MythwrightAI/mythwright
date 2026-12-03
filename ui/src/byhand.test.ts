import assert from 'node:assert/strict';
import { test } from 'node:test';
import { BY_KEEPER, BY_PEOPLE, byHand, CHOSEN_SAID, closedWhy, DECLARED_KEPT, KEPT_SAID, KEPT_WORDS, keptSaid, offered, switched, writtenChoices } from './byhand.ts';

const every = { adds: true, changes: true, columns: true, readsIn: true, removes: true };

test('a table that says nothing, or says its rows are written by hand, is offered everything it always was', () => {
  for (const table of [{}, { by_hand: true }, { by_hand: null }, null, undefined]) {
    assert.equal(byHand(table), true, JSON.stringify(table));
    assert.deepEqual(offered(table), every, JSON.stringify(table));
    assert.equal(keptSaid(table), null, JSON.stringify(table));
    assert.equal(closedWhy(table), null, JSON.stringify(table));
  }
});

test('a table whose rows are not written by hand is offered no new row, no change of a row or of its columns, no CSV read in and no row taken away: its rows are what happened', () => {
  const table = { by_hand: false };
  assert.equal(byHand(table), false);
  assert.deepEqual(offered(table), { adds: false, changes: false, columns: false, readsIn: false, removes: false });
});

test('a table whose rows are not written by hand says so at its head in a few words, and why where they are pointed at and where a field is closed', () => {
  const table = { by_hand: false };
  assert.deepEqual(keptSaid(table), { words: KEPT_WORDS, more: KEPT_SAID });
  assert.equal(closedWhy(table), KEPT_SAID);
  // A few words, and a sentence that names what writes the rows and what is not done here.
  assert.ok(KEPT_WORDS.split(' ').length <= 5, KEPT_WORDS);
  assert.match(KEPT_SAID, /commands and blueprints/);
  assert.match(KEPT_SAID, /nothing here adds a row/);
});

test('a table somebody said is written by what keeps it is offered what one its blueprint declares so is', () => {
  const table = { by_hand_chosen: false };
  assert.equal(byHand(table), false);
  assert.deepEqual(offered(table), { adds: false, changes: false, columns: false, readsIn: false, removes: false });
  assert.deepEqual(keptSaid(table), { words: KEPT_WORDS, more: CHOSEN_SAID });
  assert.equal(closedWhy(table), CHOSEN_SAID);
  assert.match(CHOSEN_SAID, /Rows written by/);
});

test('who writes the rows is chosen of two, and People is closed for a table its blueprint declares kept', () => {
  const said = (table: { by_hand?: boolean | null; by_hand_chosen?: boolean | null }) => writtenChoices(table).map((one) => [one.label, one.chosen, one.closed ?? null]);
  assert.deepEqual(said({}), [[BY_PEOPLE, true, null], [BY_KEEPER, false, null]]);
  assert.deepEqual(said({ by_hand_chosen: false }), [[BY_PEOPLE, false, null], [BY_KEEPER, true, null]]);
  assert.deepEqual(said({ by_hand: false }), [[BY_PEOPLE, false, DECLARED_KEPT], [BY_KEEPER, true, null]]);
});

test('a table switched is as the daemon then says it: a choice that comes to what is declared is no choice', () => {
  type Table = { name: string; by_hand?: boolean | null; by_hand_chosen?: boolean | null };
  const reading: Table = { name: 'reading' };
  const chosen: Table = { name: 'reading', by_hand_chosen: false };
  const runs: Table = { name: 'runs', by_hand: false };
  assert.deepEqual(switched(reading, false), { name: 'reading', by_hand_chosen: false });
  assert.deepEqual(switched(chosen, true), { name: 'reading', by_hand_chosen: null });
  assert.deepEqual(switched(runs, false), { name: 'runs', by_hand: false, by_hand_chosen: null });
  assert.equal(byHand(switched(reading, false)), false);
});
