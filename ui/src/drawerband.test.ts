import assert from 'node:assert/strict';
import { test } from 'node:test';
import { overBy } from './drawerband.ts';

test("a drawer beside the page lies over none of it: the page is narrower instead, its row ending at its edge (card 1241)", () => {
  assert.equal(overBy(400, 'min(400px, calc(100% - 20px))', false), 0);
});

test("a drawer over the page keeps as much of the page's top row free at its right, so its buttons stay in sight", () => {
  // A workbench narrower than 800 px, or a split's narrow right group: no room is taken off the page.
  assert.equal(overBy(400, '0px', false), 400);
  assert.equal(overBy(399.6, ' 0px ', false), 400);
  assert.equal(overBy(400, '', false), 400);
});

test('with no drawer open, or on a phone where the drawer has the screen, nothing is kept free', () => {
  assert.equal(overBy(null, '0px', false), 0);
  assert.equal(overBy(390, '0px', true), 0);
});
