import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Board, Item } from './api.ts';
import { arrived, counting, dropBefore, heldOf, keptSince, leftOf, LONG, more, pageCards, pageTaken, partsIndex, placed, read, shownAs, totalOf } from './longcolumns.ts';

const card = (id: string, status: string, position: number, more: Record<string, unknown> = {}): Item =>
  ({ id, project: 'shop', number: Number(id.split('-')[1]), title: id, body: '', status, assignee: null, labels: [], more, position, created_by: 'user:ada', created: 0, updated: 0 }) as Item;

/** A board read a window at a time: `done` has 80 cards and two of them, its newest, are in hand. */
const windowed = (): Board => ({
  project: 'shop',
  columns: ['ready', 'done'],
  items: [card('shop-1', 'ready', 1), card('shop-80', 'done', 80), card('shop-79', 'done', 79)],
  windows: { ready: { total: 1, sort: 'placed', after: null }, done: { total: 80, sort: 'arrived', after: 'x' } },
});

test('a long column as placed is shown from where cards arrive, and any other as it is asked', () => {
  assert.equal(shownAs('placed', LONG + 1), 'arrived');
  assert.equal(shownAs(null, LONG + 1), 'arrived');
  assert.equal(shownAs('placed', LONG), 'placed');
  assert.equal(shownAs('newest', 800), 'newest');
  assert.deepEqual(arrived([card('a-1', 'done', 1), card('a-3', 'done', 3), card('a-2', 'done', 2)]).map((one) => one.id), ['a-3', 'a-2', 'a-1']);
});

test('a column read a window at a time counts every card it has, and says how many are not in hand', () => {
  const board = windowed();
  assert.equal(totalOf(board, 'done'), 80);
  assert.equal(leftOf(board, 'done'), 78);
  assert.equal(leftOf(board, 'ready'), 0);
  const whole = { ...board, windows: undefined };
  assert.equal(totalOf(whole, 'done'), 2, 'read whole, what is in hand is all there is');
  assert.equal(leftOf(whole, 'done'), 0);
});

test('a card added, moved and taken away is counted where it went, once for each word', () => {
  let board = counting(windowed(), 'shop-81', { topic: 'board.item.created', status: 'done' });
  assert.equal(totalOf(board, 'done'), 81);
  board = counting(board, 'shop-1', { topic: 'board.item.moved', from: 'ready', to: 'done' });
  assert.deepEqual([board.windows!.ready!.total, board.windows!.done!.total], [0, 82]);
  board = counting(board, 'shop-79', { topic: 'board.item.removed', status: 'done' });
  assert.equal(board.windows!.done!.total, 81);
  assert.ok(!board.items.some((one) => one.id === 'shop-79'), 'taken out of hand');
  // One taken away that was not in hand is counted out of the column its word says.
  board = counting(board, 'shop-5', { topic: 'board.item.removed', status: 'done' });
  assert.equal(board.windows!.done!.total, 80);
  assert.equal(counting(board, 'shop-80', { topic: 'board.item.updated' }), board, 'a change counts nothing');
});

test('a card read again is put in place by itself, and one changed among those not read is left out', () => {
  const board = windowed();
  const renamed = { ...card('shop-80', 'done', 80), title: 'Renamed' };
  const after = read(board, 'shop-80', renamed, false);
  assert.equal(after.items.find((one) => one.id === 'shop-80')?.title, 'Renamed');
  assert.equal(after.items[0], board.items[0], 'every other card is the one it was, so it is not drawn again');
  assert.equal(read(board, 'shop-3', card('shop-3', 'done', 3), false), board, 'changed where Done was not read');
  assert.ok(read(board, 'shop-3', card('shop-3', 'done', 81), true).items.some((one) => one.id === 'shop-3'), 'moved or added there, it is put in');
  assert.ok(read(board, 'shop-2', card('shop-2', 'ready', 2), false).items.some((one) => one.id === 'shop-2'), 'a column read whole takes it');
  assert.ok(!read(board, 'shop-80', null, false).items.some((one) => one.id === 'shop-80'), 'gone, it is taken out');
});

test('a reading of the whole board asked before a card was read again by itself keeps the card as it is in hand', () => {
  const read = [card('shop-1', 'ready', 1), card('shop-2', 'ready', 2), card('shop-3', 'done', 3)];
  const renamed = { ...card('shop-2', 'ready', 2), title: 'Renamed where it is' };
  const added = card('shop-4', 'ready', 4);
  const inHand = [card('shop-1', 'ready', 1), renamed, added];
  // The reading was asked at 5: shop-2 was read again at 6, shop-4 added at 7, shop-3 taken away at 8; shop-1 read at 2.
  const since = new Map([['shop-1', 2], ['shop-2', 6], ['shop-4', 7], ['shop-3', 8]]);
  const kept = keptSince(read, inHand, since, 5);
  assert.deepEqual(kept.map((one) => one.id), ['shop-1', 'shop-2', 'shop-4']);
  assert.equal(kept.find((one) => one.id === 'shop-2'), renamed, 'renamed since, it stays renamed');
  assert.equal(kept[0], read[0], 'read by itself before the reading was asked, it is as the reading says');
  assert.equal(keptSince(read, inHand, since, 8), read, 'asked after all of them, the reading is as it is');
  assert.equal(keptSince(read, null, since, 5), read, 'with nothing in hand, the reading');
  assert.deepEqual(keptSince(read, [], new Map([['shop-2', 6]]), 5).map((one) => one.id), ['shop-1', 'shop-3'], 'read again and not yet in hand, it waits for its own reading');
});

test('the next window of a column is taken in once, with where to read on', () => {
  const board = windowed();
  const next = more(board, 'done', [card('shop-79', 'done', 79), card('shop-78', 'done', 78)], 'y', 80, 'arrived');
  assert.deepEqual(next.items.map((one) => one.id), ['shop-1', 'shop-80', 'shop-79', 'shop-78']);
  assert.deepEqual(next.windows!.done, { total: 80, sort: 'arrived', after: 'y' });
  assert.equal(leftOf(next, 'done'), 77);
});

test('a card let go in a column shown from where cards arrive is placed by the order it is shown in', () => {
  const shown = [{ id: 'c' }, { id: 'b' }, { id: 'a' }];
  assert.equal(dropBefore(shown, 'b', false), 'b', 'as placed, before the card it was let go above');
  assert.equal(dropBefore(shown, null, false), null);
  assert.equal(dropBefore(shown, 'c', true), null, 'above the first shown is the foot as placed');
  assert.equal(dropBefore(shown, 'b', true), 'c', 'above a card is before the one shown above it');
  assert.equal(dropBefore(shown, null, true), 'a', 'below them all is before the last shown');
  assert.equal(dropBefore([], null, true), null);
});

test("a card's parts are counted of the cards in hand and of those the board said of the rest", () => {
  const items = [card('shop-1', 'ready', 1), card('shop-2', 'done', 2, { part_of: 'shop-1' }), card('shop-3', 'ready', 3, { part_of: 'shop-1' })];
  const rest: Board['rest'] = [
    ['shop-4', 'done', 'shop-1'],
    ['shop-2', 'ready', 'shop-1'],
  ];
  assert.deepEqual(partsIndex(items, rest, 'done').get('shop-1'), { parts: ['shop-2', 'shop-3', 'shop-4'], done: 2 }, 'one in hand is as it is in hand');
});

test('a column draws the cards in its sight and a margin, the rest stood by spacers as tall as they are', () => {
  const heights = Array.from({ length: 100 }, () => 90);
  // 90 tall and 10 apart: a hundred apart each.
  const top = placed(heights, 10, 0, 500, 200);
  assert.deepEqual([top.first, top.last, top.above], [0, 7, 0]);
  assert.equal(top.below, 100 * 100 - 10 - (8 * 100 - 10));
  const down = placed(heights, 10, 3000, 500, 200);
  assert.deepEqual([down.first, down.last, down.above], [28, 37, 2800]);
  assert.equal(down.above + (down.last - down.first + 1) * 100 - 10 + down.below, 100 * 100 - 10, 'the whole height kept');
  assert.deepEqual(placed([], 10, 0, 500), { first: 0, last: -1, above: 0, below: 0 });
});

test('a page of a column read by its rank stands in place of what of the column was in hand, and says which page it is', () => {
  const board = windowed();
  const page = [card('shop-60', 'done', 60), card('shop-59', 'done', 59)];
  const turned = pageTaken(board, 'done', 10, page, 'y', 80, 'arrived');
  assert.deepEqual(turned.items.filter((item) => item.status === 'done').map((item) => item.id), ['shop-60', 'shop-59']);
  assert.deepEqual(turned.items.filter((item) => item.status === 'ready').map((item) => item.id), ['shop-1'], 'the other columns as they were');
  assert.deepEqual(turned.pages, { done: 10 });
  assert.deepEqual(turned.windows?.done, { total: 80, sort: 'arrived', after: 'y' });
  assert.equal(totalOf(turned, 'done'), 80);
  // A card that went elsewhere since is not put in the column.
  const moved = pageTaken(board, 'done', 1, [card('shop-7', 'ready', 7)], null, 80, 'arrived');
  assert.equal(moved.items.some((item) => item.id === 'shop-7'), false);
});

test('a card that came to a column read a page at a time is shown on the page only where its rank falls inside it', () => {
  const ids = (cards: { id: string }[]) => cards.map((one) => one.id);
  const page = ['c-26', 'c-27', 'c-28'].map((id) => ({ id }));
  const held = ids(page);
  const before = { id: 'new-top' };
  const between = { id: 'new-mid' };
  const after = { id: 'new-end' };
  const ordered = [before, page[0]!, between, page[1]!, page[2]!, after];
  assert.deepEqual(ids(pageCards(ordered, held, 1, 25, 'more')), ['c-26', 'new-mid', 'c-27', 'c-28'], 'before the page and after it, on pages of their own');
  assert.deepEqual(ids(pageCards(ordered, held, 0, 25, 'more')), ['new-top', 'c-26', 'new-mid', 'c-27', 'c-28'], 'before the first page is on it');
  assert.deepEqual(ids(pageCards(ordered, held, 1, 25, null)), ['c-26', 'new-mid', 'c-27', 'c-28', 'new-end'], 'after the last page, with nothing past it, is on it');
  assert.deepEqual(ids(pageCards(ordered, held, 1, 3, null)), ['c-26', 'new-mid', 'c-27'], 'never more than a page: the last is pushed on');
  assert.deepEqual(ids(pageCards(ordered, undefined, 1, 2, null)), ['new-top', 'c-26'], 'nothing said of what was read: the first so many');
});

test('a board read a column\'s window at a time says what was read of each column', () => {
  assert.deepEqual(heldOf(windowed()).held, { ready: ['shop-1'], done: ['shop-80', 'shop-79'] });
  const whole = { ...windowed(), windows: undefined };
  assert.equal(heldOf(whole).held, undefined);
});
