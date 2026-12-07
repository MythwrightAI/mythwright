import assert from 'node:assert/strict';
import { test } from 'node:test';
import { placeOf } from './placesaid.ts';

test("the bar over a project's thing whose page names it says the project, never the thing's name twice", () => {
  assert.equal(placeOf({ kind: 'library', project: 'lifeos', name: 'docs' }), 'lifeos');
  assert.equal(placeOf({ kind: 'board', project: 'shop' }), 'shop');
  assert.equal(placeOf({ kind: 'table', project: 'shop', name: 'interests' }), 'shop');
  assert.equal(placeOf({ kind: 'mockups', project: 'shop', name: 'screens' }), 'shop');
  assert.equal(placeOf({ kind: 'repo', project: 'shop' }), 'shop');
  assert.equal(placeOf({ kind: 'git', project: 'shop' }), 'shop');
});

test('anything else is said as its tab says it', () => {
  assert.equal(placeOf({ kind: 'channel', id: 'ch_1' }), null);
  assert.equal(placeOf({ kind: 'file', project: 'shop', path: 'docs/intro.md' }), null);
  assert.equal(placeOf({ kind: 'settings' }), null);
});
