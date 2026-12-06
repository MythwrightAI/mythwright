import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Collection } from './api.ts';
import type { Field } from './table.ts';
import { thingsFrom, withThings } from './arranged.ts';
import { cleaned, isGone, isPinned, isThing, keptOf, NOTHING, pin, pinnedNow, projectOf } from './lately.ts';
import type { Known } from './lately.ts';
import { askedFor, datesOf, newestOf, newestSaid, newestTitle, pinNewestLabel, touches } from './newest.ts';
import { addressed } from './rowsapi.ts';
import { fromKept, keptAs, tabAt, tabKey } from './tab.ts';
import type { Tab } from './tab.ts';
import { ALL } from './workspaces.ts';

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, ...more }) as Field;
const table = (name: string, store: Collection['store'], fields: Field[], title?: string): Collection =>
  ({ project: 'life', name, store, fields, views: [], owner: null, ...(title ? { title } : {}) }) as unknown as Collection;
const days = table('days', 'documents', [field('title', 'text', { required: true }), field('path', 'text'), field('day', 'date'), field('week', 'record')]);
const tasks = table('tasks', 'local', [field('title', 'text', { required: true }), field('due', 'date', { label_chosen: 'Due on' } as Partial<Field>), field('done', 'date')]);
const row = (id: string, data: Record<string, unknown>) => ({ id, data }) as never;
const daily = newestOf('life', 'days', 'day');

test('a pin of the newest is kept as an address of its table and date, and read back as the same pin', () => {
  assert.equal(keptAs(daily), '/newest/life/days/day');
  assert.deepEqual(fromKept('/newest/life/days/day'), daily);
  assert.deepEqual(fromKept('#/newest/life/days/day'), daily);
  // Names that say a slash or a space are kept whole, each part apart.
  const odd = newestOf('my life', 'days/old', 'the day');
  assert.deepEqual(fromKept(keptAs(odd)!), odd);
  assert.equal(fromKept('/newest/life/days'), null);
  assert.equal(fromKept('/newest/life/days/day/more'), null);
  assert.equal(tabKey(daily), 'newest:life:days:day');
  // An address of before that says it opens the pin, which opens the row it is now.
  assert.deepEqual(tabAt('/#/newest/life/days/day'), { tab: daily, shown: {} });
});

test('an arrangement that pins the newest keeps it among what was pinned before, and one of before reads as it did', () => {
  const before = { groups: [], pinned: [], things: ['/board/shop', '/file/shop/docs/readme.md'] };
  assert.deepEqual(thingsFrom(before), [
    { kind: 'board', project: 'shop' },
    { kind: 'file', project: 'shop', path: 'docs/readme.md' },
  ]);
  const after = withThings(before, [...thingsFrom(before), daily]);
  assert.deepEqual(after.things, ['/board/shop', '/file/shop/docs/readme.md', '/newest/life/days/day']);
  assert.deepEqual(thingsFrom(after).at(-1), daily);
  // A browser's copy of pins kept before the account kept them reads the pin too.
  assert.deepEqual(keptOf(JSON.stringify({ pinned: [daily] })).pinned, [daily]);
});

test('a pin of the newest is a thing kept to hand, pinned and unpinned as any other, never among what was lately opened', () => {
  assert.equal(isThing(daily), true);
  assert.equal(isThing({ kind: 'newest', project: 'life', name: '', by: 'day' } as Tab), false);
  const pinned = pin(NOTHING, daily, true);
  assert.equal(isPinned(pinned, daily), true);
  assert.equal(isPinned(pinned, newestOf('life', 'days', 'other')), false);
  assert.equal(isPinned(pin(pinned, daily, false), daily), false);
  assert.equal(projectOf(daily, { projects: null, declared: {}, running: {} }), 'life');
});

test('a pin of the newest is passed over while its table is not declared, or its rows were refused', () => {
  const known: Known = { projects: ['life'], declared: { life: ['days'] }, running: {} };
  assert.equal(isGone(daily, known), false);
  assert.equal(isGone(daily, { ...known, declared: { life: ['weeks'] } }), true);
  assert.equal(isGone(daily, { ...known, projects: ['shop'] }), true);
  assert.equal(isGone(daily, { ...known, refused: [tabKey(daily)] }), true);
  assert.deepEqual(pinnedNow({ recent: [], pinned: [daily] }, { ...known, refused: [tabKey(daily)] }, ALL, []), []);
  assert.deepEqual(pinnedNow({ recent: [], pinned: [daily] }, known, ALL, []), [daily]);
  // The account's pin is kept: only what was lately opened is cleaned of what is gone.
  assert.deepEqual(cleaned({ recent: [], pinned: [daily] }, { ...known, refused: [tabKey(daily)] }).pinned, []);
});

test('the dates a table may be pinned by are its date fields, and none of a board or mockups', () => {
  assert.deepEqual(datesOf(days), ['day']);
  assert.deepEqual(datesOf(tasks), ['due', 'done']);
  assert.deepEqual(datesOf(table('notes', 'local', [field('title', 'text')])), []);
  assert.deepEqual(datesOf(table('board', 'local', [field('due', 'date')])), []);
  assert.deepEqual(datesOf(table('screens', 'mockups', [field('day', 'date')])), []);
});

test('the newest is asked as one row, latest first by the date', () => {
  assert.deepEqual(askedFor(daily), { sort: { field: 'day', down: true }, limit: 1 });
  assert.equal(addressed(askedFor(daily)), '?sort=day&down=1&limit=1');
});

test('the menu says the date only where the table has more than one', () => {
  assert.equal(pinNewestLabel(days, 'day', false, false), 'Pin the newest');
  assert.equal(pinNewestLabel(days, 'day', true, false), 'Unpin the newest');
  assert.equal(pinNewestLabel(tasks, 'due', false, true), 'Pin the newest by Due on');
  assert.equal(pinNewestLabel(tasks, 'done', true, true), 'Unpin the newest by done');
});

test("the pin's line is the newest row's title, and what it is of before it is read or while there is none", () => {
  assert.equal(newestTitle(daily, days, undefined), 'Newest of Days');
  assert.equal(newestTitle(daily, days, { row: null }), 'Days: none yet');
  assert.equal(newestTitle(daily, days, { row: row('life-days:2026-12-06', { title: 'Sunday', path: '2026-12-06', day: '2026-12-06' }) }), 'Sunday');
  // A document with no title is called by its file's name, as its library calls it.
  assert.equal(newestTitle(daily, days, { row: row('life-days:2026-12-07', { path: '2026-12-07', day: '2026-12-07' }) }), '2026-12-07');
  const due = newestOf('life', 'tasks', 'due');
  assert.equal(newestTitle(due, tasks, { row: row('life-tasks-3', { title: 'File taxes', due: '2026-12-09' }) }), 'File taxes');
  // Its table not read, or refused: what it is of, by its name as it reads.
  assert.equal(newestTitle(daily, undefined, undefined), 'Newest of Days');
  assert.equal(newestTitle(daily, days, 'refused'), 'Newest of Days');
  assert.equal(newestSaid(due, tasks), 'The newest of Tasks by Due on: it moves to a later one as it is added');
});

test('what is heard of its table, or of its project that names no table, reads the pin again; nothing else does', () => {
  assert.equal(touches(daily, 'record.created', { project: 'life', collection: 'days' }), true);
  assert.equal(touches(daily, 'record.removed', { project: 'life', collection: 'days' }), true);
  assert.equal(touches(daily, 'record.created', { project: 'life', collection: 'weeks' }), false);
  assert.equal(touches(daily, 'record.created', { project: 'shop', collection: 'days' }), false);
  assert.equal(touches(daily, 'collection.ensured', { project: 'life', name: 'days' }), true);
  assert.equal(touches(daily, 'collection.ensured', { project: 'life', name: 'weeks' }), false);
  const written: Record<string, unknown> = { project: 'life', path: 'notes/days/2026-12-07.md' };
  assert.equal(touches(daily, 'project.file.changed', written), true);
  assert.equal(touches(daily, 'record.commented', { project: 'life', collection: 'days' }), false);
  assert.equal(touches(daily, 'record.created', null), false);
});
