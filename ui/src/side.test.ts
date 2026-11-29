import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fitSide, LEAST_SIDE, SIDE_LEAP, SIDE_STEP, sideKeyed, sideOf, sideRange, USUAL_SIDE } from './side.ts';

test('the side panel is as wide as it was dragged to, within what can be read and what leaves the page room', () => {
  assert.equal(fitSide(320, 1600), 320);
  assert.equal(fitSide(40, 1600), LEAST_SIDE, 'no narrower than a name can be read in');
  assert.equal(fitSide(900, 1600), 560, 'no wider than it is ever useful');
  assert.equal(fitSide(500, 800), 336, 'the page keeps its share of a small window');
  assert.equal(fitSide(300, 500), LEAST_SIDE, 'in a window with no room it is as narrow as it goes');
});

test('the width that was kept is the width it comes back with', () => {
  assert.equal(sideOf('310'), 310);
  assert.equal(sideOf(null), USUAL_SIDE);
  assert.equal(sideOf('wide'), USUAL_SIDE);
  assert.equal(sideOf('20'), USUAL_SIDE);
  assert.equal(sideOf('5000'), USUAL_SIDE);
});

test('the edge says the least and the most the side panel can be in the window it is in', () => {
  assert.deepEqual(sideRange(1600), { least: LEAST_SIDE, most: 560 });
  assert.deepEqual(sideRange(800), { least: LEAST_SIDE, most: 336 });
  assert.deepEqual(sideRange(500), { least: LEAST_SIDE, most: LEAST_SIDE }, 'a window with no room has nothing between them');
});

test('an arrow on the edge moves it a step, a bigger one with Shift, and Home and End put it at either end', () => {
  assert.equal(sideKeyed('ArrowRight', false, 252, 1600), 252 + SIDE_STEP);
  assert.equal(sideKeyed('ArrowLeft', false, 252, 1600), 252 - SIDE_STEP);
  assert.equal(sideKeyed('ArrowRight', true, 252, 1600), 252 + SIDE_LEAP);
  assert.equal(sideKeyed('ArrowLeft', true, 300, 1600), 300 - SIDE_LEAP);
  assert.equal(sideKeyed('Home', false, 300, 1600), LEAST_SIDE);
  assert.equal(sideKeyed('End', true, 300, 1600), 560);
  assert.equal(sideKeyed('ArrowLeft', false, LEAST_SIDE + 10, 1600), LEAST_SIDE, 'never past the least');
  assert.equal(sideKeyed('ArrowRight', true, 500, 1600), 560, 'never past the most');
  assert.equal(sideKeyed('ArrowRight', false, 330, 800), 336, 'nor past what leaves the page its share');
  assert.equal(sideKeyed('ArrowUp', false, 252, 1600), null, 'a key that is not the edge\'s moves nothing');
  assert.equal(sideKeyed('Enter', false, 252, 1600), null);
});
