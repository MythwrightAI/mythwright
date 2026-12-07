import { test } from 'node:test';
import assert from 'node:assert/strict';
import { linkedShown, otherRows, severalSaid, shownFields } from './linkedrows.ts';
import type { LinkedRows } from './linkedrows.ts';
import type { Field } from './table.ts';

const row = (id: string, table = 'articles', updated = 1) => ({ table, field: 'url', row: { id, data: {}, updated } as never });
const found = (rows: ReturnType<typeof row>[], more = false): LinkedRows => ({ project: 'shop', url: 'https://a.example/x', rows, more });

test('a link is no row, one row, or several, and several are never one chosen for the reader', () => {
  assert.equal(linkedShown(null), 'none');
  assert.equal(linkedShown(found([])), 'none');
  assert.equal(linkedShown(found([row('a')])), 'one');
  assert.equal(linkedShown(found([row('a')], true)), 'several');
  assert.equal(linkedShown(found([row('a'), row('b', 'kept')])), 'several');
});

test('several rows are said with how many tables they are of', () => {
  assert.equal(severalSaid(found([row('a'), row('b')])), 'This link is in 2 rows. Open the one to change.');
  assert.equal(severalSaid(found([row('a'), row('b', 'kept')], true)), 'This link is in 2 or more rows of 2 tables. Open the one to change.');
});

test('the fields shown leave out the link, the name, a button, a page of words and what every row has', () => {
  const field = (name: string, kind = 'text', more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });
  const shown = shownFields([field('title'), field('url'), field('rating', 'choice'), field('notes'), field('go', 'button'), field('body', 'document'), field('created', 'date', { stamp: true })], { field: 'url' }, 'title');
  assert.deepEqual(shown.map((one) => one.name), ['rating', 'notes']);
});

test('rows read again are drawn again only where they are other rows, or one was written since', () => {
  assert.equal(otherRows(null, found([row('a')])), true);
  assert.equal(otherRows(found([row('a')]), found([row('a')])), false);
  assert.equal(otherRows(found([row('a')]), found([row('a', 'articles', 2)])), true);
  assert.equal(otherRows(found([row('a')]), found([row('a')], true)), true);
});
