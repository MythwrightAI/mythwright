import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fieldsOf, openKey, openRead, openToggled, viewKept, viewOf, viewsOf } from './linkedopen.ts';
import type { Opening } from './linkedopen.ts';
import type { Field } from './table.ts';

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more }) as Field;

// A listing: what it is called, its title, a long description, its tags, its status, and the product it is of.
const listings: Opening = {
  name: 'listings',
  fields: [field('name', 'text', { calls: 1 }), field('title', 'text'), field('description', 'text'), field('tags', 'list'), field('status', 'choice'), field('product', 'record', { of: ['products'] })],
  views: [],
};
const names = (fields: Field[]) => fields.map((one) => one.name);

test('a table that keeps no view is shown in place by its own look, first; one that keeps a shared view by that', () => {
  assert.deepEqual(viewsOf(listings).map((one) => one.name), ['listings']);
  const kept = { ...listings, views: [{ name: 'Live', kind: 'table', by: null, visibility: 'shared' as const }] };
  assert.deepEqual(viewsOf(kept).map((one) => one.name), ['Live']);
  // A private view is the reader's own beside the table's look, never in its place.
  const mine = { ...listings, views: [{ name: 'Mine', kind: 'table', by: null, visibility: 'private' as const }] };
  assert.deepEqual(viewsOf(mine).map((one) => one.name), ['listings', 'Mine']);
});

test('the reader’s own changes to the first view are what shows, as their page of the table shows it', () => {
  const drafted = { ...listings, drafts: [{ name: 'listings', kind: 'table', by: null, hides: ['tags'] }] };
  assert.deepEqual(names(fieldsOf(drafted, viewOf(drafted, null), 'product')).includes('tags'), false);
});

test('a section shows the view chosen for it while it is there, and the first once it is gone', () => {
  const two = { ...listings, views: [{ name: 'All', kind: 'table', by: null }, { name: 'Short', kind: 'table', by: null, hides: ['description'] }] };
  assert.equal(viewOf(two, 'Short').name, 'Short');
  assert.equal(viewOf(two, null).name, 'All');
  assert.equal(viewOf(two, 'Gone').name, 'All');
});

test('the fields shown are the view’s, in the order its columns stand, less the field that names the row above', () => {
  const view = viewOf(listings, null);
  // The table's own order: what it is known by first, then by kind (a choice, a list, long text last).
  assert.deepEqual(names(fieldsOf(listings, view, 'product')), ['name', 'status', 'tags', 'description', 'title']);
  assert.deepEqual(names(fieldsOf(listings, view)), ['name', 'status', 'product', 'tags', 'description', 'title']);
  // An order somebody put the columns in, and a view's own order of them.
  const chosen = { ...listings, fields: [listings.fields[0]!, listings.fields[1]!, listings.fields[2]!, listings.fields[3]!, listings.fields[4]!, listings.fields[5]!], order_chosen: ['name', 'title', 'description', 'tags', 'status', 'product'] };
  assert.deepEqual(names(fieldsOf(chosen, view, 'product')), ['name', 'title', 'description', 'tags', 'status']);
  assert.deepEqual(names(fieldsOf(chosen, { ...view, columns: ['tags', 'title'] }, 'product')), ['name', 'tags', 'title', 'description', 'status']);
  // What the view leaves out is left out; what a row is known by never is.
  assert.deepEqual(names(fieldsOf(chosen, { ...view, hides: ['tags', 'name'] }, 'product')), ['name', 'title', 'description', 'status']);
});

test('what the table keeps for itself, and a document’s text and place, are never shown in place', () => {
  const kept = { ...listings, fields: [...listings.fields, field('worker', 'text', { hidden: true, quiet: true })] };
  assert.equal(names(fieldsOf(kept, viewOf(kept, null))).includes('worker'), false);
  const notes: Opening = { name: 'quarters', store: 'documents', fields: [field('title', 'text'), field('body', 'document'), field('path', 'text'), field('year', 'record', { of: ['years'] })], views: [] };
  assert.deepEqual(names(fieldsOf(notes, viewOf(notes, null), 'year')), ['title']);
});

test('what is open is kept by the row it is under, its section and itself; opened again it closes', () => {
  const etsy = openKey('shop-products-1', 'listings', 'product', 'shop-listings-1');
  assert.equal(etsy, 'shop-products-1 listings.product shop-listings-1');
  assert.deepEqual(openToggled([], etsy), [etsy]);
  assert.deepEqual(openToggled([etsy, 'b'], etsy), ['b']);
  // The oldest opened goes first past the most kept.
  assert.deepEqual(openToggled(['a', 'b', 'c'], 'd', 3), ['b', 'c', 'd']);
});

test('what was kept is read as a list of keys, and anything else kept there as nothing', () => {
  assert.deepEqual(openRead('["a","b"]'), ['a', 'b']);
  assert.deepEqual(openRead('["a",3,null]'), ['a']);
  assert.deepEqual(openRead('{"a":1}'), []);
  assert.deepEqual(openRead('not json'), []);
  assert.deepEqual(openRead(null), []);
});

test('a section’s view is kept by its project, its table and the field that names', () => {
  assert.equal(viewKept('shop', 'listings', 'product'), 'client.within.view.shop.listings.product');
});
