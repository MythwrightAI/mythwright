import assert from 'node:assert/strict';
import { test } from 'node:test';
import { boardStep, columnChosen, columnLetters, gridStep, paneCycle, paneOrder, paneToward, treeFind, treeStep } from './keymoves.ts';
import type { BoardLane, PaneBox, TreeLine } from './keymoves.ts';

// Projects (open), shop (open) with Board and Files under it, docs (folded), then Factory (open) with Activity.
const tree: TreeLine[] = [
  { level: 1, open: true, name: 'Projects' },
  { level: 2, open: true, name: 'shop' },
  { level: 3, open: null, name: 'Board' },
  { level: 3, open: false, name: 'Files' },
  { level: 2, open: false, name: 'docs' },
  { level: 1, open: true, name: 'Factory' },
  { level: 2, open: null, name: 'Activity' },
];

test('down and up go through the lines of a tree that show, and stop at its ends', () => {
  assert.deepEqual(treeStep(tree, 0, 'down'), { focus: 1 });
  assert.deepEqual(treeStep(tree, 6, 'down'), null, 'nothing under the last line');
  assert.deepEqual(treeStep(tree, 3, 'up'), { focus: 2 });
  assert.deepEqual(treeStep(tree, 0, 'up'), null);
  assert.deepEqual(treeStep(tree, 4, 'top'), { focus: 0 });
  assert.deepEqual(treeStep(tree, 4, 'end'), { focus: 6 });
  assert.deepEqual(treeStep(tree, -1, 'down'), { focus: 0 }, 'from no line, to the first');
  assert.deepEqual(treeStep([], 0, 'down'), null);
});

test('opening a line unfolds it, goes into it once it is unfolded, and presses one that nothing folds under', () => {
  assert.deepEqual(treeStep(tree, 3, 'open'), { toggle: 3 }, 'a folded line unfolds');
  assert.deepEqual(treeStep(tree, 1, 'open'), { focus: 2 }, 'an unfolded line is gone into');
  assert.deepEqual(treeStep(tree, 2, 'open'), { press: 2 }, 'a line with nothing under it opens its page');
  assert.deepEqual(treeStep([{ level: 1, open: true, name: 'empty' }], 0, 'open'), null, 'an unfolded line with nothing under it stays');
});

test('folding a line folds it, and from one folded or with nothing under it goes up to the line it is under', () => {
  assert.deepEqual(treeStep(tree, 1, 'fold'), { toggle: 1 });
  assert.deepEqual(treeStep(tree, 2, 'fold'), { focus: 1 }, 'Board is under shop');
  assert.deepEqual(treeStep(tree, 4, 'fold'), { focus: 0 }, 'docs is under Projects');
  assert.deepEqual(treeStep(tree, 6, 'fold'), { focus: 5 });
  assert.deepEqual(treeStep([{ level: 1, open: false, name: 'top' }], 0, 'fold'), null, 'a folded line at the top goes nowhere');
});

test('letters typed in a tree go to the next name they begin, round again, and the same letter again to the next', () => {
  assert.equal(treeFind(tree, 0, 'f'), 3, 'Files, after Projects');
  assert.equal(treeFind(tree, 3, 'f'), 5, 'then Factory');
  assert.equal(treeFind(tree, 5, 'ff'), 3, 'the same letter again goes on, round again');
  assert.equal(treeFind(tree, 0, 'fa'), 5, 'more letters match from where the keyboard is');
  assert.equal(treeFind(tree, 5, 'fa'), 5, 'and keep the line that already matches');
  assert.equal(treeFind(tree, 0, 'SHO'), 1, 'whatever the case');
  assert.equal(treeFind(tree, 0, 'zz'), -1);
  assert.equal(treeFind(tree, 0, ''), -1);
});

test('the arrows go through a table cell by cell and stop at its edges', () => {
  assert.deepEqual(gridStep({ row: 0, col: 0 }, 'right', 3, 4), { row: 0, col: 1 });
  assert.deepEqual(gridStep({ row: 0, col: 3 }, 'right', 3, 4), { row: 0, col: 3 }, 'the last column stays');
  assert.deepEqual(gridStep({ row: 0, col: 0 }, 'left', 3, 4), { row: 0, col: 0 });
  assert.deepEqual(gridStep({ row: 1, col: 2 }, 'down', 3, 4), { row: 2, col: 2 });
  assert.deepEqual(gridStep({ row: 2, col: 2 }, 'down', 3, 4), { row: 2, col: 2 });
  assert.deepEqual(gridStep({ row: 0, col: 2 }, 'up', 3, 4), { row: 0, col: 2 });
  assert.deepEqual(gridStep({ row: 1, col: 2 }, 'start', 3, 4), { row: 1, col: 0 });
  assert.deepEqual(gridStep({ row: 1, col: 0 }, 'end', 3, 4), { row: 1, col: 3 });
  assert.deepEqual(gridStep({ row: 9, col: 9 }, 'left', 3, 4), { row: 2, col: 2 }, 'from past the table, its last cell first');
  assert.deepEqual(gridStep({ row: 0, col: 0 }, 'down', 0, 4), null, 'an empty table has nowhere');
});

test('Tab goes on to the next cell and round to the next row, and leaves the table past its last cell', () => {
  assert.deepEqual(gridStep({ row: 0, col: 2 }, 'next', 3, 4), { row: 0, col: 3 });
  assert.deepEqual(gridStep({ row: 0, col: 3 }, 'next', 3, 4), { row: 1, col: 0 });
  assert.deepEqual(gridStep({ row: 2, col: 3 }, 'next', 3, 4), null);
  assert.deepEqual(gridStep({ row: 1, col: 0 }, 'prev', 3, 4), { row: 0, col: 3 });
  assert.deepEqual(gridStep({ row: 0, col: 0 }, 'prev', 3, 4), null);
});

// Backlog with three cards, Ready empty, Doing with one, Done with two read and more to read.
const board: BoardLane[] = [
  { cards: ['a-1', 'a-2', 'a-3'], more: false },
  { cards: [], more: false },
  { cards: ['a-4'], more: false },
  { cards: ['a-5', 'a-6'], more: true },
];

test('on a board down and up go through a column, and down past its last card read to Show more', () => {
  assert.deepEqual(boardStep(board, { column: 0, card: 0 }, 'down'), { column: 0, card: 1 });
  assert.deepEqual(boardStep(board, { column: 0, card: 2 }, 'down'), null, 'nothing under the last of a column read whole');
  assert.deepEqual(boardStep(board, { column: 3, card: 1 }, 'down'), { more: 3 }, 'a column with more to read');
  assert.deepEqual(boardStep(board, { column: 0, card: 1 }, 'up'), { column: 0, card: 0 });
  assert.deepEqual(boardStep(board, { column: 0, card: 0 }, 'up'), null);
  assert.deepEqual(boardStep(board, { column: 0, card: 1 }, 'top'), { column: 0, card: 0 });
  assert.deepEqual(boardStep(board, { column: 0, card: 0 }, 'end'), { column: 0, card: 2 });
});

test('left and right go to the nearest column with cards, at the same place or its last card', () => {
  assert.deepEqual(boardStep(board, { column: 0, card: 2 }, 'right'), { column: 2, card: 0 }, 'over the empty column, to the last card of one');
  assert.deepEqual(boardStep(board, { column: 2, card: 0 }, 'right'), { column: 3, card: 0 });
  assert.deepEqual(boardStep(board, { column: 3, card: 1 }, 'left'), { column: 2, card: 0 });
  assert.deepEqual(boardStep(board, { column: 2, card: 0 }, 'left'), { column: 0, card: 0 });
  assert.deepEqual(boardStep(board, { column: 0, card: 0 }, 'left'), null, 'nothing left of the first');
  assert.deepEqual(boardStep(board, { column: 3, card: 0 }, 'right'), null);
  assert.deepEqual(boardStep(board, { column: -1, card: -1 }, 'down'), { column: 0, card: 0 }, 'from no card, to the first there is');
  assert.deepEqual(boardStep([{ cards: [], more: false }], { column: -1, card: -1 }, 'down'), null);
});

test('the columns a card is moved to are chosen by their letter or their place', () => {
  assert.deepEqual(columnLetters(4), ['a', 'b', 'c', 'd']);
  assert.equal(columnLetters(40).length, 26);
  assert.equal(columnChosen('c', 4), 2);
  assert.equal(columnChosen('1', 4), 0);
  assert.equal(columnChosen('4', 4), 3);
  assert.equal(columnChosen('0', 12), 9, 'nought is the tenth');
  assert.equal(columnChosen('e', 4), -1, 'past the columns there are');
  assert.equal(columnChosen('5', 4), -1);
  assert.equal(columnChosen('escape', 4), -1);
});

// The frame as it stands: the rail, the side panel, a split of two groups each with its tabs over its page, and the drawer over the right.
const box = (id: string, kind: PaneBox['kind'], left: number, top: number, right: number, bottom: number): PaneBox => ({ id, kind, left, top, right, bottom });
const frame: PaneBox[] = [
  box('drawer', 'drawer', 900, 40, 1280, 800),
  box('page:b', 'page', 640, 40, 900, 800),
  box('tabs:b', 'tabs', 640, 0, 900, 40),
  box('page:a', 'page', 300, 40, 640, 800),
  box('tabs:a', 'tabs', 300, 0, 640, 40),
  box('side', 'side', 50, 0, 300, 800),
  box('rail', 'rail', 0, 0, 50, 800),
];

test('F6 goes through the panes in order, a group of a split its tabs then its page, round again', () => {
  assert.deepEqual(
    paneOrder(frame).map((one) => one.id),
    ['rail', 'side', 'tabs:a', 'page:a', 'tabs:b', 'page:b', 'drawer'],
  );
  assert.equal(paneCycle(frame, 'side', 1), 'tabs:a');
  assert.equal(paneCycle(frame, 'drawer', 1), 'rail', 'round again');
  assert.equal(paneCycle(frame, 'rail', -1), 'drawer', 'Shift and F6 back');
  assert.equal(paneCycle(frame, null, 1), 'rail', 'from nowhere, the first');
  assert.equal(paneCycle(frame, null, -1), 'drawer');
  assert.equal(paneCycle([], null, 1), null);
});

test('Ctrl and W then h, j, k or l go to the pane that way, as Vim goes between windows', () => {
  assert.equal(paneToward(frame, 'page:a', 'h'), 'side');
  assert.equal(paneToward(frame, 'side', 'h'), 'rail');
  assert.equal(paneToward(frame, 'rail', 'h'), null, 'nothing left of the rail');
  assert.equal(paneToward(frame, 'page:a', 'l'), 'page:b', 'the page beside it, not the tabs over it');
  assert.equal(paneToward(frame, 'page:b', 'l'), 'drawer');
  assert.equal(paneToward(frame, 'page:a', 'k'), 'tabs:a', 'the tabs over the page');
  assert.equal(paneToward(frame, 'tabs:b', 'j'), 'page:b');
  assert.equal(paneToward(frame, 'tabs:a', 'h'), 'side');
  assert.equal(paneToward(frame, 'drawer', 'h'), 'page:b');
  assert.equal(paneToward(frame, 'nowhere', 'h'), null);
});
