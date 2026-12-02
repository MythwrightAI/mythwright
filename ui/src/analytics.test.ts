import assert from 'node:assert/strict';
import { test } from 'node:test';
import { analysedOf, dayOf, faceOf, everyDay, isOurs, joined, nextSort, query, sinceOf, sortCounts, whoOf } from './analytics.ts';
import type { Counted, FeedLine } from './analytics.ts';

const DAY = 86_400_000;
const NOON = Date.parse('2026-11-30T12:00:00Z');

const count = (actor: string, who: string, made: number, last: number): Counted => ({ actor, who, made, moved: 0, finished: 0, changed: 0, commented: 0, lines: made, last });
const line = (seq: number, ts: number): FeedLine => ({ seq, ts, record: 'shop-1', title: null, topic: 'board.item.moved', kind: 'moved', actor: 'user:a', who: 'Ann', said: '' });

test('what is asked says only what holds anything, in the order given', () => {
  assert.equal(query({ by: 'agent:builder', kind: undefined, record: '', since: 5 }), '?by=agent%3Abuilder&since=5');
  assert.equal(query({}), '');
});

test('a span begins so many days back, and all of it at the beginning', () => {
  assert.equal(sinceOf('7d', NOON), NOON - 7 * DAY);
  assert.equal(sinceOf('all', NOON), 0);
});

test('a day is the one the asker s clock says, as the daemon writes it', () => {
  assert.equal(dayOf(NOON, 0), '2026-11-30');
  assert.equal(dayOf(NOON, 13 * 60), '2026-12-01');
  assert.equal(dayOf(NOON, -13 * 60), '2026-11-29');
});

test('every day of a span is drawn, those nobody looked on as nought', () => {
  const days = everyDay([{ day: '2026-11-29', views: 3, viewers: 2 }], NOON - 2 * DAY, NOON, 0);
  assert.deepEqual(days, [
    { day: '2026-11-28', views: 0, viewers: 0 },
    { day: '2026-11-29', views: 3, viewers: 2 },
    { day: '2026-11-30', views: 0, viewers: 0 },
  ]);
  // All of it begins at the first day anybody looked.
  assert.equal(everyDay([{ day: '2026-11-29', views: 1, viewers: 1 }], 0, NOON, 0).length, 2);
  assert.equal(everyDay([], 0, NOON, 0).length, 1);
});

test('the counts are as answered until a column is chosen, then by it most first, then least first, then as answered again', () => {
  const counts = [count('user:a', 'Ann', 1, 30), count('agent:b', 'builder', 5, 20), count('user:c', 'Cy', 3, 10)];
  assert.deepEqual(sortCounts(counts, null), counts);
  let sorted = nextSort(null, 'made');
  assert.deepEqual(sortCounts(counts, sorted).map((one) => one.who), ['builder', 'Cy', 'Ann']);
  sorted = nextSort(sorted, 'made');
  assert.deepEqual(sortCounts(counts, sorted).map((one) => one.who), ['Ann', 'Cy', 'builder']);
  assert.equal(nextSort(sorted, 'made'), null);
  // By name, from A.
  assert.deepEqual(sortCounts(counts, nextSort(null, 'who')).map((one) => one.who), ['Ann', 'builder', 'Cy']);
});

test('whoever is counted may be what the feed is held to, by name', () => {
  assert.deepEqual(whoOf([count('user:c', 'Cy', 1, 1), count('agent:b', 'builder', 1, 1)]), [
    { actor: 'agent:b', who: 'builder' },
    { actor: 'user:c', who: 'Cy' },
  ]);
});

test('the newest window read again goes before what was read on from it, each line once', () => {
  const kept = [line(5, 50), line(4, 40), line(3, 30)];
  const fresh = [line(7, 70), line(6, 60), line(5, 50)];
  assert.deepEqual(joined(fresh, kept).map((one) => one.seq), [7, 6, 5, 4, 3]);
});

test('only the table s own history and views are news of its Analytics', () => {
  assert.equal(isOurs({ topic: 'collection.history', data: { project: 'shop', name: 'board' } }, 'shop', 'board'), true);
  assert.equal(isOurs({ topic: 'collection.history', data: { project: 'shop', name: 'notes' } }, 'shop', 'board'), false);
  assert.equal(isOurs({ topic: 'collection.viewed', data: { project: 'shop', collection: 'board' } }, 'shop', 'board'), true);
  assert.equal(isOurs({ topic: 'board.item.moved', data: { project: 'shop' } }, 'shop', 'board'), false);
});

test('a board offers its Analytics in its head, and a table or a library on its gear', () => {
  assert.deepEqual(analysedOf({ kind: 'board', project: 'shop' }), { project: 'shop', name: 'board', button: true });
  assert.deepEqual(analysedOf({ kind: 'table', project: 'shop', name: 'stock' }), { project: 'shop', name: 'stock', button: false });
  assert.equal(analysedOf({ kind: 'channel', id: 'ch_1' }), null);
});

test('the factory s bot is drawn by its own face and called the bot, an agent called an agent, and a person by their face alone', () => {
  assert.deepEqual(faceOf('system', 'conductor'), { actor: 'bot:conductor', word: 'bot' });
  assert.deepEqual(faceOf('agent:builder', 'builder'), { actor: 'agent:builder', word: 'agent' });
  assert.deepEqual(faceOf('user:acct_1', 'Ada'), { actor: 'user:acct_1', word: null });
});
