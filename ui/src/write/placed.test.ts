import assert from 'node:assert/strict';
import { test } from 'node:test';
import { firstInSight, inSight, sightOf } from './placed.ts';

const span = (top: number, bottom: number) => ({ top, bottom });

test('a caret with any of it between the top and the bottom of what is seen is in sight, and one above or below is not', () => {
  const sight = span(100, 800);
  assert.ok(inSight(span(400, 420), sight));
  assert.ok(inSight(span(90, 110), sight), 'cut by the top');
  assert.ok(!inSight(span(-1800, -1780), sight), 'at the top of an article read far down');
  assert.ok(!inSight(span(80, 100), sight), 'just above');
  assert.ok(!inSight(span(800, 820), sight), 'just below');
});

test('the caret goes to the first block that begins in sight, not one begun above it', () => {
  const sight = span(100, 800);
  const blocks = [span(-900, -400), span(-400, 120), span(130, 300), span(310, 600)];
  assert.equal(firstInSight(blocks, sight), 2);
});

test('where one block fills the sight, or none is in it, no block is the one, and the first line in sight is', () => {
  const sight = span(100, 800);
  assert.equal(firstInSight([span(-900, 50), span(60, 2000)], sight), null);
  assert.equal(firstInSight([span(900, 1000)], sight), null);
  assert.equal(firstInSight([], sight), null);
});

test('what is seen is what scrolls, held to the window, under a head held over it', () => {
  assert.deepEqual(sightOf(span(48, 1200), span(0, 860), 40), span(88, 860));
  assert.deepEqual(sightOf(span(-20, 500), span(0, 860), 0), span(0, 500));
});
