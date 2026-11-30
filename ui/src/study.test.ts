import assert from 'node:assert/strict';
import { test } from 'node:test';
import { answering, answerOf, counted, daySaid, dueOf, GRADES, gradeOfKey, left, nextDue, scheduling, studiedBy } from './study.ts';
import type { Field, Row } from './table.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
const row = (id: string, data: Record<string, unknown>): Row => ({ id, number: 0, data, position: 0, created: 0, updated: 0 });

test('the rows due are those whose day has come, the earliest first, then the new ones as they were handed', () => {
  const rows = [
    row('new-1', { title: 'a' }),
    row('later', { due: '2026-12-01' }),
    row('today', { due: '2026-11-29' }),
    row('long-ago', { due: '2026-10-01' }),
    row('new-2', { due: '' }),
    row('not-a-day', { due: 'soon' }),
  ];
  assert.deepEqual(
    dueOf(rows, 'due', '2026-11-29').map((one) => one.id),
    ['long-ago', 'today', 'new-1', 'new-2', 'not-a-day'],
  );
  assert.equal(nextDue(rows, 'due', '2026-11-29'), '2026-12-01');
  assert.equal(nextDue(rows, 'due', '2026-12-01'), null);
  // A field named otherwise is gone by.
  assert.deepEqual(dueOf([row('x', { next: '2099-01-01' })], 'next', '2026-11-29'), []);
});

test('what a study has left is what is due less what was graded since it began', () => {
  const due = [row('a', {}), row('b', {}), row('c', {})];
  assert.deepEqual(left(due, new Set(['b'])).map((one) => one.id), ['a', 'c']);
  assert.equal(counted(12, 3), '12 due · 3 done');
});

test('a row is answered by the text the view names, else its answer, else its body, and never by a field that is no text', () => {
  const fields = [field('title', 'text'), field('answer', 'text'), field('notes', 'document'), field('due', 'date'), field('body', 'text')];
  assert.equal(answerOf(fields, 'notes'), 'notes');
  assert.equal(answerOf(fields, null), 'answer');
  assert.equal(answerOf(fields, 'due'), 'answer');
  assert.equal(answerOf([field('title', 'text'), field('body', 'text')], null), 'body');
  assert.equal(answerOf([field('title', 'text')], undefined), null);
  assert.deepEqual(answering(fields, 'title').map((one) => one.name), ['answer', 'notes', 'body']);
});

test('the schedule applied to the table says what it goes by; the usual names where none is', () => {
  const running = [
    { id: 'i-1', blueprint: 'std/spaced@1', params: { table: 'other' } },
    { id: 'i-2', blueprint: 'std/spaced@1', params: { table: 'flashcards', due: 'next', grade: 'how', grades: ['no', 'barely', 'yes', 'easily'] } },
  ];
  assert.deepEqual(studiedBy(running, 'flashcards'), { due: 'next', grade: 'how', grades: ['no', 'barely', 'yes', 'easily'], instance: 'i-2' });
  assert.deepEqual(studiedBy(running, 'cards'), { due: 'due', grade: 'grade', grades: GRADES, instance: null });
  assert.deepEqual(studiedBy([{ id: 'i-3', blueprint: 'std/spaced@1', params: { table: 'cards', grades: ['one'] } }], 'cards').grades, GRADES);
});

test('the keys 1 to 4 grade, and nothing else does', () => {
  assert.deepEqual(['1', '2', '3', '4', '5', '0', ' ', 'a'].map(gradeOfKey), [0, 1, 2, 3, null, null, null, null]);
});

test('a day is said as a heading says one, with its year where it is not this one', () => {
  assert.equal(daySaid('2026-12-05', '2026-11-29'), '5 Dec');
  assert.equal(daySaid('2027-01-02', '2026-11-29'), '2 Jan 2027');
});

test('the schedule is applied to the table by its name, its days counted in the zone it is given', () => {
  assert.deepEqual(scheduling('maths', 'flashcards', 'Europe/Zagreb'), {
    project: 'maths',
    blueprint: 'std/spaced',
    key: 'spaced-flashcards',
    params: { project: 'maths', table: 'flashcards', zone: 'Europe/Zagreb' },
    wait: true,
  });
});
