import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bounded, loadSaid, OFF, pageSize, pageIn, pagesSaid, pageSizeOf, pagesOf, pageTyped, PAGES_MOST, spanOf, turned } from './paging.ts';

test('a size typed is a whole number from one to what one reading answers, else nothing', () => {
  assert.equal(pageSizeOf('40'), 40);
  assert.equal(pageSizeOf(' 1 '), 1);
  assert.equal(pageSizeOf(String(PAGES_MOST)), PAGES_MOST);
  for (const wrong of ['0', '201', '2.5', '-3', 'fifty', '']) assert.equal(pageSizeOf(wrong), null, wrong);
});

test('the line says the size of a page, or Off where the view is read as it is scrolled', () => {
  assert.equal(loadSaid(null), 'Off');
  assert.equal(loadSaid(50), '50 per page');
});

test('a view that says nothing is paged as its reader has it where it is a table, one that says Off never is, and a size said is the size', () => {
  const cases: [number | null | undefined, 'table' | 'board', string, number | null][] = [
    [undefined, 'table', '50', 50],
    [null, 'table', '75', 75],
    [null, 'table', 'off', null],
    [OFF, 'table', '50', null],
    [25, 'table', 'off', 25],
    [null, 'board', '50', null],
    [OFF, 'board', '50', null],
    [25, 'board', '50', 25],
  ];
  for (const [said, as, usual, size] of cases) assert.equal(pageSize(said, as, usual), size, JSON.stringify([said, as, usual]));
});

test('rows come to pages of a size, an empty view to one page, and a page asked past the last is the last', () => {
  assert.equal(pagesOf(6000, 50), 120);
  assert.equal(pagesOf(6001, 50), 121);
  assert.equal(pagesOf(0, 50), 1);
  assert.equal(pageIn(500, 6000, 50), 119);
  assert.equal(pageIn(-1, 6000, 50), 0);
  assert.deepEqual(spanOf(2, 6000, 50), { from: 100, to: 150 });
  assert.deepEqual(spanOf(1, 70, 50), { from: 50, to: 70 }, 'the last page holds what is left');
  assert.deepEqual(spanOf(9, 70, 50), { from: 50, to: 70 }, 'a page past the end is the last, as the rows went');
  assert.deepEqual(spanOf(0, 0, 50), { from: 0, to: 0 });
});

test('the pager says of how many pages, and of at least how many while the rows are being counted', () => {
  assert.equal(pagesSaid(6000, 50), 'of 120');
  assert.equal(pagesSaid(6000, 50, false), 'of at least 120');
  assert.equal(pagesSaid(0, 50), 'of 1');
});

test('a page typed is a whole number from one to the last page, counted from nought, else nothing', () => {
  assert.equal(pageTyped('1', 6000, 50), 0);
  assert.equal(pageTyped(' 37 ', 6000, 50), 36);
  assert.equal(pageTyped('120', 6000, 50), 119);
  assert.equal(pageTyped('1', 0, 50), 0, 'an empty view has its one page');
  for (const wrong of ['0', '121', '2.5', '-3', 'ten', '', '1e2']) assert.equal(pageTyped(wrong, 6000, 50), null, wrong);
});

test('a reading is never asked past the ends of the page it fills', () => {
  const page = { from: 100, to: 150 };
  assert.equal(bounded({ at: 100, rank: 100 }, 100, page), 50, 'from its first row, its rows');
  assert.equal(bounded({ after: 'a', rank: 120 }, 100, page), 30, 'on from a row of it, as far as its end');
  assert.equal(bounded({ before: 'b', rank: 130 }, 100, page), 30, 'back from a row of it, as far back as its start');
  assert.equal(bounded({ start: true, rank: 0 }, 100, { from: 0, to: 25 }), 25);
  assert.equal(bounded({ at: 100, rank: 100 }, 20, page), 20, 'nor more than a reading asks');
  assert.equal(bounded({ at: 100, rank: 100 }, 100, null), 100, 'no page, as it was');
  assert.equal(bounded({ at: 150, rank: 150 }, 100, page), 1, 'still something asked');
});

test('the page of each band is kept by its key, the first kept as nothing', () => {
  assert.deepEqual(turned({}, '*', 3), { '*': 3 });
  assert.deepEqual(turned({ '*': 3, '=a': 1 }, '*', 0), { '=a': 1 });
});
