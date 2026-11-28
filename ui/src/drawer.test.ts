import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CLEAR, drawerOf, fitDrawer, LEAST_DRAWER, USUAL_DRAWER } from './drawer.ts';

test('the drawer is as wide as it was dragged to, within what a form can be filled in at and the workbench it lies over', () => {
  assert.equal(fitDrawer(520, 1200), 520);
  assert.equal(fitDrawer(40, 1200), LEAST_DRAWER, 'no narrower than a form can be filled in at');
  assert.equal(fitDrawer(5000, 1200), 1200 - CLEAR, 'no wider than the workbench, clear of its edges');
  assert.equal(fitDrawer(520, 500), 500 - CLEAR, 'a narrow window gives it what there is');
  assert.equal(fitDrawer(520, 200), 200 - CLEAR, 'and one narrower than its least gives it that');
  assert.equal(fitDrawer(520, 0), 0, 'never less than nothing');
});

test('the width that was kept is the width the drawer comes back with', () => {
  assert.equal(drawerOf('520'), 520);
  assert.equal(drawerOf(null), USUAL_DRAWER);
  assert.equal(drawerOf('wide'), USUAL_DRAWER);
  assert.equal(drawerOf('20'), USUAL_DRAWER, 'one narrower than it can be is not one it was left at');
  assert.equal(drawerOf('90000'), USUAL_DRAWER);
});
