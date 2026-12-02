import assert from 'node:assert/strict';
import { test } from 'node:test';
import { BASE, inRow, markAt, slides } from './slidemark.ts';
import type { Placing } from './slidemark.ts';

test('a tab is placed from its row padding edge and scrolled with what the row holds, whatever moves the two together', () => {
  const row = { left: 300, top: 40, width: 400, height: 30, clientLeft: 0, clientTop: 0, scrollLeft: 0, scrollTop: 0 };
  assert.deepEqual(inRow({ left: 360, top: 40, width: 80, height: 30 }, row), { left: 60, top: 0, width: 80, height: 30 });
  // Scrolled along by 50, the tab is drawn 50 further left and is where it was in the row.
  assert.deepEqual(inRow({ left: 310, top: 40, width: 80, height: 30 }, { ...row, scrollLeft: 50 }), { left: 60, top: 0, width: 80, height: 30 });
  // The row and the tab moved together (a drawer coming in) change nothing.
  assert.deepEqual(inRow({ left: 460, top: 52, width: 80, height: 30 }, { ...row, left: 400, top: 52 }), { left: 60, top: 0, width: 80, height: 30 });
  // A row's border is not inside it.
  assert.deepEqual(inRow({ left: 361, top: 41, width: 80, height: 30 }, { ...row, clientLeft: 1, clientTop: 1 }), { left: 60, top: 0, width: 80, height: 30 });
});

test('across, the mark lies along the foot of the tab as wide as it; down, beside the place at its top', () => {
  assert.equal(markAt('x', { left: 60, top: 0, width: 80, height: 30 }), `translate(60px, 30px) scaleX(${80 / BASE})`);
  assert.equal(markAt('x', { left: 12.345678, top: 0.5, width: 123.456, height: 29.5 }), 'translate(12.35px, 30px) scaleX(1.2345)');
  // Held to the screen's own pixels where it is drawn: both ends on a pixel, at two to a CSS pixel.
  assert.equal(markAt('x', { left: 12.3, top: 0.2, width: 80.3, height: 30.1 }, 2), `translate(12.5px, 30.5px) scaleX(${Math.round((80 / BASE) * 10000) / 10000})`);
  assert.equal(markAt('y', { left: 10, top: 79.999, width: 36, height: 34 }), 'translate(10px, 80px)');
});

test('the same place is written the same way, so that it is seen as no move', () => {
  assert.equal(markAt('x', { left: 60.0001, top: 0, width: 80.0001, height: 30 }), markAt('x', { left: 60, top: 0, width: 80, height: 30 }));
});

test('the mark slides from one tab chosen to another, and is put at once drawn first, from no tab, following a tab, or where less motion is asked for', () => {
  const at: Placing = { was: true, other: true, drawn: true, moving: false, still: false };
  const cases: [string, Partial<Placing>, boolean][] = [
    ['another tab chosen', {}, true],
    ['drawn the first time, or after no tab was chosen', { was: false }, false],
    ['the same tab, made wider or moved', { other: false }, false],
    ['the same tab while it slides (made wider as it was chosen): it goes on sliding to where it is now', { other: false, moving: true }, true],
    ['less motion asked for', { still: true }, false],
    ['less motion asked for while it slides', { still: true, moving: true }, false],
    ['a row not drawn (put away)', { drawn: false }, false],
  ];
  for (const [what, change, want] of cases) assert.equal(slides({ ...at, ...change }), want, what);
});
