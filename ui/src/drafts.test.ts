import assert from 'node:assert/strict';
import { test } from 'node:test';
import { asDrafted, draftOf, goesTo, isPrivate, keptByName, sameAs, whoSees } from './drafts.ts';
import { changed } from './table.ts';
import type { Field, View } from './table.ts';

const board: View = { name: 'board', kind: 'board', by: 'status', visibility: 'shared' };
const mine: View = { name: 'Mine', kind: 'table', by: null, visibility: 'private', owner: 'user:mira' };

test('a view is private only where the daemon says so: one from before, or a blueprint’s, is shared', () => {
  assert.equal(isPrivate(mine), true);
  assert.equal(isPrivate(board), false);
  assert.equal(isPrivate({}), false);
  assert.equal(isPrivate(undefined), false);
});

test('the views are drawn as the reader changed them, each draft in place of its view and nothing else moved', () => {
  const draft: View = { ...board, only: { labels: ['ui'] } };
  assert.deepEqual(asDrafted([board, mine], [draft]), [draft, mine]);
  assert.deepEqual(asDrafted([board, mine], undefined), [board, mine]);
  assert.equal(draftOf([draft], 'board'), draft);
  assert.equal(draftOf([draft], 'Mine'), undefined);
});

test('a view is read by its name where the table keeps it or the reader keeps a draft of it, judged by one table', () => {
  // A table that keeps no view: its own look is read by no name until the reader's first change to it is saved.
  assert.equal(keptByName([], undefined, 'ledger'), false);
  assert.equal(keptByName([], [{ name: 'ledger', kind: 'table', by: null, sorts: [{ field: 'sum', down: true }] }], 'ledger'), true);
  assert.equal(keptByName([board, mine], undefined, 'board'), true);
  assert.equal(keptByName([board, mine], [], 'Mine'), true);
  assert.equal(keptByName([board, mine], [{ ...board }], 'Table 2'), false);
});

test('a change to a view everybody sees is the reader’s draft; a new view, a rename and a change to one’s own are saved', () => {
  const kept = [board, mine];
  assert.equal(goesTo(kept, kept, { name: 'board' }), 'draft');
  assert.equal(goesTo(kept, kept, { name: 'Mine' }), 'save');
  assert.equal(goesTo(kept, kept, { name: 'Table 2' }), 'save');
  assert.equal(goesTo(kept, kept, { name: 'Lanes', was: 'board' }), 'save');
  // The look a table is drawn with where it keeps no view is everybody's, and a change to it is a draft.
  const first: View = { name: 'notes', kind: 'list', by: null };
  assert.equal(goesTo([], [first], { name: 'notes' }), 'draft');
});

test('a change that comes back to the view as it is saved is no draft, whatever order its filter was chosen in', () => {
  const saved = { name: 'board', kind: 'board', by: 'status', only: { labels: ['ui', 'ops'] }, sort: null, columns: null };
  assert.equal(sameAs({ ...saved, only: { labels: ['ops', 'ui'], kind: [] }, sort: 'placed' }, saved), true);
  assert.equal(sameAs({ ...saved, only: null }, { ...saved, only: {} }), true);
  assert.equal(sameAs({ ...saved, sort: 'newest' }, saved), false);
  assert.equal(sameAs({ ...saved, columns: ['b', 'a'] }, { ...saved, columns: ['a', 'b'] }), false);
});

test('the view menu says once who sees a view, and that private is not private from whoever runs the machine', () => {
  assert.match(whoSees(mine), /only you/);
  assert.match(whoSees(mine), /whoever runs this machine/i);
  assert.match(whoSees(board), /everybody who may read this table/);
});

test('a view laid out another way and back is no draft: it comes to the view as it is saved', () => {
  const field = (name: string, kind: string, of: string[] = [], hidden = false): Field => ({ name, kind, of, required: false, ...(hidden ? { hidden } : {}) }) as Field;
  // A choice before the one the board goes by, as a board's priority is, and fields left out to begin with.
  const fields = [field('priority', 'choice', ['low', 'high']), field('status', 'choice', ['todo', 'done']), field('title', 'text'), field('question', 'text', [], true), field('asker', 'text', [], true)];
  const saved: View = { name: 'board', kind: 'board', by: 'status', saved: false, visibility: 'shared' };
  const as = (kind: string) => (view: View) => ({ name: view.name, kind: kind });
  const tabled = changed(fields, [saved], 'board', as('table'));
  const back = changed(fields, [{ ...saved, ...tabled } as View], 'board', as('board'));
  const plain = changed(fields, [saved], 'board', as('board'));
  assert.equal(back.by, 'status', 'back on the choice it went by');
  assert.equal(sameAs(back, plain), true);
  assert.equal(sameAs(tabled, plain), false);
  // What it leaves out is said in any order.
  assert.equal(sameAs({ ...plain, hides: ['question', 'asker'] }, { ...plain, hides: ['asker', 'question'] }), true);
});
