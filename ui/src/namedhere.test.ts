import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LINKED, linkedOf, linkedOffers, linkedText, shownCalled, shownOf, toggled } from './namedhere.ts';
import type { Field } from './table.ts';

const field = (name: string, more: Partial<Field> = {}): Field => ({ name, kind: 'text', of: [], required: false, ...more }) as Field;
const called = (table: string) => ({ days: 'Days', weeks: 'Weeks' })[table] ?? table;
const fields: Record<string, Field[]> = { days: [field('title'), field('week', { kind: 'record', of: ['weeks'] }), field('also', { kind: 'records', of: ['weeks'], label_chosen: 'Also in' }), field('mood')] };
const fieldOf = (table: string, name: string) => fields[table]?.find((one) => one.name === name);

test('a Linked entries block is read as its table, its column and what it shows, and written back the same', () => {
  const read = linkedOf('table: days\nby: week\nshow: mood, title\n');
  assert.deepEqual(read, { table: 'days', by: 'week', show: ['mood', 'title'] });
  assert.equal(linkedText(read as never), 'table: days\nby: week\nshow: mood, title');
  assert.deepEqual(linkedOf('table: days\nby: week'), { table: 'days', by: 'week', show: [] });
  assert.equal(linkedText({ table: 'days', by: 'week', show: [] }), 'table: days\nby: week');
});

test('a Linked entries block that cannot be read says what is wrong, in one line', () => {
  const wrong = (text: string) => (linkedOf(text) as { wrong: string }).wrong;
  assert.match(wrong('by: week'), /which table/);
  assert.match(wrong('table: days'), /which column of days/);
  assert.match(wrong('table: days\nby: week\ncolour: red'), /`colour` is not said/);
  assert.match(wrong('table days'), /is not a line/);
});

test('the columns a block shows are those it says that are there, toggled in place', () => {
  const linked = { table: 'days', by: 'week', show: ['mood', 'gone', 'title'] };
  assert.deepEqual(shownOf(linked, fields.days!).map((one) => one.name), ['mood', 'title']);
  assert.deepEqual(toggled(linked, 'gone').show, ['mood', 'title']);
  assert.deepEqual(toggled({ ...linked, show: [] }, 'mood').show, ['mood']);
});

test('a relation shown on a row is called by its table, and by its column too where its table names the row twice', () => {
  const week = { table: 'days', field: 'week' };
  const also = { table: 'days', field: 'also' };
  assert.equal(shownCalled(week, [week], called, fieldOf), 'Days');
  assert.equal(shownCalled(also, [week, also], called, fieldOf), 'Days · Also in');
});

test('the / menu offers Linked entries once for each column that names the page, as a block of code to be drawn', () => {
  const offered = linkedOffers([{ table: 'days', field: 'week' }], called, fieldOf);
  assert.equal(offered.length, 1);
  assert.equal(offered[0]!.title, 'Linked entries: Days by Week');
  assert.equal(offered[0]!.text, '```' + LINKED + '\ntable: days\nby: week\n```');
});
