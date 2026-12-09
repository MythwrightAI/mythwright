import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bandEnd, carriesRow, rowMiddle } from './drawerband.ts';

test("a page's own drawer carries the page's action row in its head, which covers it (card 1218)", () => {
  assert.equal(carriesRow(true, false), true);
});

test('a drawer of anything else, or any on a phone, leaves the row where it stands', () => {
  // A link, a document or a row peeked at: its head has the buttons of what it shows.
  assert.equal(carriesRow(false, false), false);
  // On a phone the drawer has the screen, and the page is seen again once it is put away.
  assert.equal(carriesRow(true, true), false);
  assert.equal(carriesRow(false, true), false);
});

test("the head keeps at its right the room the action row had at its right in its page, its padding and the page's scrollbar (card 1166)", () => {
  // No scrollbar: the row's padding alone.
  assert.equal(bandEnd({ right: 1280 }, { right: 1280 }, 20), 20);
  // A scrollbar of 11 px at the page's edge, the row ending before it.
  assert.equal(bandEnd({ right: 880 }, { right: 869 }, 20), 31);
  // Never less than nothing, whatever is read mid-way.
  assert.equal(bandEnd({ right: 800 }, { right: 900 }, 20), 0);
});

test("the head holding the page's row has its middle where the row's was, so the gear and Aa hold still (card 1166)", () => {
  // The row from 37 to 81 under a drawer whose top is 37: its middle 22 under it.
  assert.equal(rowMiddle(37, { top: 59, bottom: 59 }), 22);
  assert.equal(rowMiddle(37, { top: 58.6, bottom: 59.6 }), 22);
  // Never less than half a row, whatever is read mid-way.
  assert.equal(rowMiddle(37, { top: 20, bottom: 20 }), 14);
});
