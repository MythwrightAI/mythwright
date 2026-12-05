import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addressIn, routeOf } from './resourced.ts';

test('the address a client path says is read whole, and a path that says none is no address', () => {
  assert.equal(addressIn('/resource/table:shop/notes'), 'table:shop/notes');
  assert.equal(addressIn('/resource/record:shop/docs/shop-docs:guides:install'), 'record:shop/docs/shop-docs:guides:install');
  assert.equal(addressIn('/resource/record%3Ashop%2Fnotes%2Fshop-notes-3'), 'record:shop/notes/shop-notes-3');
  assert.equal(addressIn('/resource/project:shop#once=abc'), 'project:shop');
  for (const none of ['/shop/notes', '/resource/', '/resource/shop', '/resource/%E0%A4%A']) assert.equal(addressIn(none), null, none);
});

test("the route that resolves an address keeps its parts and writes whatever each holds", () => {
  assert.equal(routeOf('table:shop/notes'), '/resources/table%3Ashop/notes');
  assert.equal(routeOf('record:shop/notes/a b#c'), '/resources/record%3Ashop/notes/a%20b%23c');
});
