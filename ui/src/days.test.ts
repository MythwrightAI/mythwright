import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dayRead, daysAfter, dayWritten, isDay, isMoment, monthGrid, monthsAfter, monthWritten, todayAt, weekOf } from './days.ts';

test('a day is one the calendar has, as a date field keeps it', () => {
  assert.equal(isDay('2026-12-03'), true);
  assert.equal(isDay('2024-02-29'), true, 'a leap year has it');
  assert.equal(isDay('2026-02-29'), false);
  assert.equal(isDay('2026-13-01'), false);
  assert.equal(isDay('2026-12-3'), false);
  assert.equal(isDay(null), false);
});

test('days, weeks and months after a day go across months and years', () => {
  assert.equal(daysAfter('2026-12-31', 1), '2027-01-01');
  assert.equal(daysAfter('2026-03-01', -1), '2026-02-28');
  assert.equal(daysAfter('2026-12-03', 7), '2026-12-10');
  assert.equal(monthsAfter('2026-01-31', 1), '2026-02-28', "a month's last where it has no such date");
  assert.equal(monthsAfter('2026-12-15', 1), '2027-01-15');
  assert.equal(monthsAfter('2026-01-15', -1), '2025-12-15');
  assert.equal(monthsAfter('2024-02-29', 12), '2025-02-28');
});

test('a week is from Monday to Sunday', () => {
  assert.deepEqual(weekOf('2026-12-03'), { first: '2026-11-30', last: '2026-12-06' }, 'a Thursday');
  assert.deepEqual(weekOf('2026-11-30'), { first: '2026-11-30', last: '2026-12-06' }, 'a Monday');
  assert.deepEqual(weekOf('2026-12-06'), { first: '2026-11-30', last: '2026-12-06' }, 'a Sunday');
});

test('a month is drawn as six weeks from the Monday on or before its first', () => {
  const grid = monthGrid(2026, 11);
  assert.equal(grid.length, 42);
  assert.deepEqual(grid[0], { day: '2026-11-30', inMonth: false });
  assert.deepEqual(grid[1], { day: '2026-12-01', inMonth: true });
  assert.deepEqual(grid[31], { day: '2026-12-31', inMonth: true });
  assert.deepEqual(grid[41], { day: '2027-01-10', inMonth: false });
  assert.equal(monthGrid(2026, 5)[0]!.day, '2026-06-01', 'a month that begins on a Monday begins its first week');
});

test('what is typed is read as people write a day, and nothing else is one', () => {
  const today = '2026-12-03';
  const cases: [string, string | null][] = [
    ['2026-12-19', '2026-12-19'],
    ['2026/12/19', '2026-12-19'],
    ['2026-2-3', '2026-02-03'],
    ['Dec 19, 2026', '2026-12-19'],
    ['december 19 2026', '2026-12-19'],
    ['19 Dec 2026', '2026-12-19'],
    ['19th December 2027', '2027-12-19'],
    ['Dec 19', '2026-12-19'],
    ['  sept 1 ', '2026-09-01'],
    ['today', today],
    ['Tomorrow', '2026-12-04'],
    ['yesterday', '2026-12-02'],
    ['Feb 30', null],
    ['2026-02-30', null],
    ['3/12/2026', null],
    ['ma 3', null],
    ['', null],
    ['next week', null],
  ];
  for (const [typed, day] of cases) assert.equal(dayRead(typed, today), day, typed);
});

test('a day and a month are written as the reader reads them', () => {
  assert.equal(dayWritten('2026-12-03', 'en-US'), 'Dec 3, 2026');
  assert.equal(dayWritten('2026-12-03', 'en-GB'), '3 Dec 2026');
  assert.equal(dayWritten('soon', 'en-US'), 'soon', 'what is no day is said as it is');
  // A day with its time is said with its time, in the reader's zone (card 1093).
  const at = new Date(Date.parse('2026-12-07T18:17:00+01:00'));
  const there = at.toLocaleString('en-US', { day: 'numeric', month: 'short', year: 'numeric', hour: 'numeric', minute: '2-digit' });
  assert.equal(dayWritten('2026-12-07T18:17:00+01:00', 'en-US'), there);
  assert.match(there, /^Dec [67], 2026, \d{1,2}:\d{2}\s[AP]M$/);
  assert.equal(monthWritten(2026, 11, 'en-US'), 'December 2026');
  assert.equal(todayAt(new Date(2026, 11, 3, 23, 59)), '2026-12-03', "the reader's own day, not the zone's of the system");
});

test('a date with its time is a day, a T, the time and the zone where said', () => {
  for (const kept of ['2026-12-07T18:17', '2026-12-07T18:17:05', '2026-12-07T18:17:05.250Z', '2026-12-07T18:17:00+01:00']) assert.equal(isMoment(kept), true, kept);
  for (const refused of ['2026-12-07', 'Dec 7, 6:17 PM CET', '2026-12-07 18:17', '2026-02-30T10:00', '2026-12-07T25:00', null]) assert.equal(isMoment(refused), false, String(refused));
});
