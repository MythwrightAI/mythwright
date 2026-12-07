import { test } from 'node:test';
import assert from 'node:assert/strict';
import { endWritten, levelOf, levelSaid, levelTurned, levelTyped, placesAt, placesLevel, rangeTyped } from './chartlevel.ts';

test('the whole of an axis is 100%, half of it 200%, and never less than all of it', () => {
  assert.equal(levelOf({ lo: 0, hi: 100 }, { lo: 0, hi: 100 }), 100);
  assert.equal(levelOf({ lo: 25, hi: 75 }, { lo: 0, hi: 100 }), 200);
  assert.equal(levelOf({ lo: -50, hi: 150 }, { lo: 0, hi: 100 }), 100);
  assert.equal(Math.round(levelOf({ lo: 10, hi: 100 }, { lo: 1, hi: 1000 }, true)), 300, 'a log axis by powers of ten');
});

test('an axis of words is zoomed by its places', () => {
  assert.equal(placesLevel(5, 10), 200);
  assert.equal(placesAt(200, 10), 5);
  assert.equal(placesAt(10_000, 10), 2, 'never fewer than two');
  assert.equal(placesAt(50, 10), 10, 'never more than all');
});

test('a zoom is typed as a number, with or without %, and anything else is none', () => {
  assert.equal(levelTyped('150'), 150);
  assert.equal(levelTyped(' 150 % '), 150);
  assert.equal(levelTyped('1,500%'), 1500);
  assert.equal(levelTyped('12.5'), 12.5);
  for (const none of ['', 'abc', '0', '-20', '%']) assert.equal(levelTyped(none), null, none);
  assert.equal(levelSaid(1499.6), '1,500%');
});

test('a wheel over the box is a press of zoom in for each notch up, and of zoom out for each down', () => {
  assert.deepEqual(levelTurned(0, -100), { presses: 1, kept: 0 });
  assert.deepEqual(levelTurned(0, 250), { presses: -2, kept: 50 });
  assert.deepEqual(levelTurned(60, 60), { presses: -1, kept: 20 });
  assert.deepEqual(levelTurned(0, -40), { presses: 0, kept: -40 });
});

test('a range is typed of each axis as its kind is, an empty end being that end of it all', () => {
  const all = { lo: 0, hi: 100 };
  assert.deepEqual(rangeTyped('Y', { from: '5', to: '4,703' }, 'number', all), { lo: 5, hi: 4703 });
  assert.deepEqual(rangeTyped('Y', { from: '', to: '50' }, 'number', all), { lo: 0, hi: 50 });
  assert.equal(rangeTyped('Y', { from: '', to: ' ' }, 'number', all), null, 'both empty is no zoom of it');
  assert.match(String(rangeTyped('Y', { from: '60', to: '50' }, 'number', all)), /at or after its to/);
  assert.match(String(rangeTyped('Y', { from: '0', to: '50' }, 'log', all)), /more than nothing/);
  assert.match(String(rangeTyped('Y', { from: 'ten', to: '' }, 'number', all)), /is a number/);
  const day = Date.UTC(2026, 10, 28, 16, 18);
  assert.deepEqual(rangeTyped('Date', { from: '2026-11-28T16:18', to: '2026-12-04 20:15' }, 'time', { lo: 0, hi: day * 2 }), { lo: day, hi: Date.UTC(2026, 11, 4, 20, 15) });
  assert.match(String(rangeTyped('Date', { from: 'Nov 28', to: '' }, 'time', all)), /a day and a time/);
  assert.equal(endWritten(day, 'time'), '2026-11-28T16:18');
  assert.equal(endWritten(1 / 3, 'number'), '0.333333');
});
