import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clockOf, dayAt, joined, momentSaid, tickTime, timeScale, wallOf } from './charttime.ts';

const at = (text: string) => Date.parse(`${text}Z`);

test('a time of day is read as people write one, and what is no time of day is nothing', () => {
  const cases: [string, string | null][] = [
    ['18:05', '18:05:00'],
    ['18:05:12', '18:05:12'],
    ['6:05 PM', '18:05:00'],
    ['6:00:00 PM CET', '18:00:00'],
    ['6 pm', '18:00:00'],
    ['12 AM', '00:00:00'],
    ['12:30 p.m.', '12:30:00'],
    ['T09:15:30.5Z', '09:15:30'],
    ['9:07am', '09:07:00'],
    ['6', null],
    ['6 apples', null],
    ['25:00', null],
    ['13 PM', null],
    ['2026-11-23', null],
    ['', null],
    ['soon', null],
  ];
  for (const [text, said] of cases) {
    const ms = clockOf(text);
    assert.equal(ms === null ? null : new Date(ms).toISOString().slice(11, 19), said, text);
  }
});

test('a day and the time of day written beside it are one time, on the wall clock they are written in', () => {
  assert.equal(joined('2026-11-23', '6:00:00 PM CET'), at('2026-11-23T18:00:00'));
  assert.equal(joined('2026-11-23', '09:30'), at('2026-11-23T09:30:00'));
  // A day with no time readable beside it is its start; no day is no time.
  assert.equal(joined('2026-11-23', ''), at('2026-11-23T00:00:00'));
  assert.equal(joined('2026-11-23', 'later'), at('2026-11-23T00:00:00'));
  assert.equal(joined('', '18:00'), null);
  assert.equal(dayAt('2026-12-02T10:00:00Z'), at('2026-12-02T00:00:00'));
  assert.equal(dayAt('2026-13-02'), null);
  // An instant is brought to the clock of where it is read: an hour ahead of UTC.
  assert.equal(wallOf(at('2026-11-23T17:00:00'), 60), at('2026-11-23T18:00:00'));
});

test('a time scale is ruled at hours, days, weeks, months or years as its span asks, each said as a person reads it', () => {
  const cases: [string, string, string, string[]][] = [
    // An afternoon: hours.
    ['2026-11-23T12:10:00', '2026-11-23T18:40:00', 'hour', ['12 PM', '3 PM', '6 PM']],
    // A day and a half: every twelve hours, midnight said as its day.
    ['2026-11-23T06:00:00', '2026-11-24T18:00:00', 'hour', ['12 PM', 'Nov 24', '12 PM']],
    // A day: every six hours.
    ['2026-11-23T02:00:00', '2026-11-23T22:00:00', 'hour', ['6 AM', '12 PM', '6 PM']],
    // Nine days: every two days.
    ['2026-11-22T00:00:00', '2026-12-01T00:00:00', 'day', ['Nov 23', 'Nov 25', 'Nov 27', 'Nov 29', 'Dec 1']],
    // Two months: every two weeks, on Mondays.
    ['2026-11-01T00:00:00', '2026-12-31T00:00:00', 'week', ['Nov 9', 'Nov 23', 'Dec 7', 'Dec 21']],
    // A year and a half: every six months, January said as its year.
    ['2026-03-10T00:00:00', '2027-08-10T00:00:00', 'month', ['Jul', '2027', 'Jul']],
    // Ten months: every three.
    ['2026-01-20T00:00:00', '2026-11-10T00:00:00', 'month', ['Apr', 'Jul', 'Oct']],
    // Twenty years: years, every so many.
    ['2006-01-01T00:00:00', '2026-01-01T00:00:00', 'year', ['2010', '2015', '2020', '2025']],
  ];
  for (const [from, to, unit, said] of cases) {
    const scale = timeScale(at(from), at(to), 5);
    assert.equal(scale.step.unit, unit, `${from} to ${to}`);
    assert.deepEqual(scale.said, said, `${from} to ${to}`);
    assert.ok(scale.ticks.length <= 6, `${from} to ${to}: ${scale.ticks.length} ticks`);
    assert.ok(scale.min < at(from) && scale.max > at(to), 'a little room either side of the first and the last');
    assert.ok(scale.ticks.every((tick) => tick >= scale.min && tick <= scale.max));
  }
  // One time alone has a day round it.
  const one = timeScale(at('2026-11-23T18:00:00'), at('2026-11-23T18:00:00'));
  assert.ok(one.min < at('2026-11-23T06:00:00') && one.max > at('2026-11-24T06:00:00'));
});

test('a ruling of minutes says its minutes, and a moment says its day and, where it has one, its time of day', () => {
  assert.equal(tickTime(at('2026-11-23T18:05:00'), { unit: 'minute', every: 5 }), '6:05 PM');
  assert.equal(tickTime(at('2026-11-23T18:00:00'), { unit: 'minute', every: 15 }), '6:00 PM');
  assert.equal(tickTime(at('2026-11-23T18:00:00'), { unit: 'hour', every: 1 }), '6 PM');
  assert.equal(momentSaid(at('2026-11-23T18:05:00'), true), 'Nov 23, 2026, 6:05 PM');
  assert.equal(momentSaid(at('2026-11-23T00:00:00'), false), 'Nov 23, 2026');
});

test('a span of seconds is ruled at seconds, each said with its seconds, and a moment there says them too (card 1183)', () => {
  // Thirty seconds of telemetry: every five seconds, where minutes ruled at most one line.
  const half = timeScale(at('2026-11-23T18:05:01'), at('2026-11-23T18:05:29'), 5);
  assert.deepEqual(half.step, { unit: 'second', every: 15 });
  assert.deepEqual(half.said, ['6:05:15 PM']);
  const scale = timeScale(at('2026-11-23T18:05:01'), at('2026-11-23T18:05:29'), 8);
  assert.deepEqual(scale.step, { unit: 'second', every: 5 });
  assert.deepEqual(scale.said, ['6:05:05 PM', '6:05:10 PM', '6:05:15 PM', '6:05:20 PM', '6:05:25 PM']);
  // Two minutes: every thirty seconds, the whole minute said as one.
  const two = timeScale(at('2026-11-23T18:04:50'), at('2026-11-23T18:06:10'), 5);
  assert.deepEqual(two.said, ['6:05 PM', '6:05:30 PM', '6:06 PM']);
  assert.equal(momentSaid(at('2026-11-23T18:05:07'), true), 'Nov 23, 2026, 6:05:07 PM');
});
