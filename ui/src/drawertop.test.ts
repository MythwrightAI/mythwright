import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { bandEnd, topOf } from './drawertop.ts';

const main = { top: 0 };

test("an open drawer's top is just under the action row of the page beside it", () => {
  // A board's head at 1600 wide: its action row on the title's line, under the row of tabs.
  assert.equal(topOf(main, { top: 37 }, { bottom: 80 }), 88);
  // The same at 1280, the row gone onto a line of its own under the title.
  assert.equal(topOf(main, { top: 37 }, { bottom: 118 }), 126);
  // Measured from the main area, wherever that is in the window.
  assert.equal(topOf({ top: 30 }, { top: 67 }, { bottom: 110 }), 88);
});

test('a page with no action row, or one scrolled out of sight above it, has the drawer from its top', () => {
  assert.equal(topOf(main, { top: 37 }, null), 37);
  assert.equal(topOf(main, { top: 0 }, null), 0);
  assert.equal(topOf(main, { top: 37 }, { bottom: -120 }), 37);
});

test('with no page beside it, nothing is said and the drawer stays where it was', () => {
  assert.equal(topOf(main, null, null), null);
  assert.equal(topOf(main, null, { bottom: 80 }), null);
});

test("the band keeps at its right the room the action row had at its right in its page, its padding and the page's scrollbar (card 1166)", () => {
  // No scrollbar: the row's padding alone.
  assert.equal(bandEnd({ right: 1280 }, { right: 1280 }, 20), 20);
  // A scrollbar of 11 px at the page's edge, the row ending before it.
  assert.equal(bandEnd({ right: 880 }, { right: 869 }, 20), 31);
  // Never less than nothing, whatever is read mid-way.
  assert.equal(bandEnd({ right: 800 }, { right: 900 }, 20), 0);
});
