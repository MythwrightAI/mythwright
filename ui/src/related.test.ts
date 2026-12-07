import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isBeside, isUnder, nodeFold, oneCalled, treeCalled, treeOf, underOf, upOf } from './related.ts';
import type { Linked } from './related.ts';
import type { Field } from './table.ts';

const text = (name: string): Field => ({ name, kind: 'text', of: [], required: name === 'title' });
const names = (name: string, of: string, kind: 'record' | 'records' = 'record'): Field => ({ name, kind, of: [of], required: false });
const library = (name: string, ...more: Field[]): Linked => ({ name, store: 'documents', at: `notes/${name}`, fields: [text('title'), text('body'), text('path'), ...more] });

// The five tables of `examples/period-notes/period-notes.js`, as the daemon lists them.
const years = library('years');
const quarters = library('quarters', names('year', 'years'));
const months = library('months', names('quarter', 'quarters'));
const weeks = library('weeks', names('month', 'months'));
const days = library('days', { name: 'day', kind: 'date', of: [], required: false }, names('week', 'weeks'));
const periods = [years, quarters, months, weeks, days];

test('each period hangs under the one it names, and the years under nothing', () => {
  assert.equal(upOf(years, periods), null);
  assert.deepEqual(upOf(quarters, periods), { table: 'years', field: 'year' });
  assert.deepEqual(upOf(days, periods), { table: 'weeks', field: 'week' });
  assert.deepEqual(
    periods.map((one) => isUnder(one, periods)),
    [false, true, true, true, true],
  );
});

test('the tree of the years is the five periods, from the years down to the days', () => {
  assert.deepEqual(treeOf('years', periods), ['years', 'quarters', 'months', 'weeks', 'days']);
  assert.deepEqual(underOf('months', periods), [{ table: 'weeks', field: 'month', of: 'months' }]);
  assert.deepEqual(underOf('days', periods), []);
});

test('a tree of libraries kept in folders of one folder is called by that folder', () => {
  assert.equal(treeCalled('years', periods), 'Notes');
  // Kept in folders of no one folder, it says what its top table is called.
  const apart = [{ ...years, at: 'years' }, { ...quarters, at: 'quarters' }];
  assert.equal(treeCalled('years', apart), null);
  // A table alone is no tree, wherever it is kept.
  assert.equal(treeCalled('years', [years]), null);
});

test('tables of the database that name each other are a tree of the same kind, called by their top', () => {
  const plain = (name: string, ...more: Field[]): Linked => ({ name, store: 'local', fields: [text('title'), ...more] });
  const projects = plain('projects');
  const milestones = plain('milestones', names('project', 'projects'));
  const tasks = plain('tasks', names('milestone', 'milestones'), text('notes'));
  const all = [tasks, milestones, projects];
  assert.deepEqual(treeOf('projects', all), ['projects', 'milestones', 'tasks']);
  assert.equal(treeCalled('projects', all), null);
});

test('a table hangs under the first table it names, so it is in one place in the tree', () => {
  const both = library('days', names('month', 'months'), names('week', 'weeks'));
  const all = [years, quarters, months, weeks, both];
  assert.deepEqual(upOf(both, all), { table: 'months', field: 'month' });
  assert.deepEqual(
    underOf('months', all).map((one) => one.table),
    ['days', 'weeks'],
  );
  // A goal that spans several years is under them as a quarter is.
  const goals = library('goals', names('spans', 'years', 'records'));
  assert.deepEqual(upOf(goals, [...periods, goals]), { table: 'years', field: 'spans' });
});

test('naming a table the side panel does not list, or itself, puts a table under nothing', () => {
  // The board is drawn its own way: a table of a card's attempts is a table of its own, at the top.
  const attempts: Linked = { name: 'attempts', store: 'local', fields: [names('card', 'board')] };
  assert.equal(upOf(attempts, [attempts]), null);
  const pages = library('pages', names('parent', 'pages'));
  assert.equal(upOf(pages, [pages]), null);
});

test('tables that name each other are each at the top, as neither can be inside the other', () => {
  const a = library('a', names('b', 'b'));
  const b = library('b', names('a', 'a'));
  const c = library('c', names('a', 'a'));
  const all = [a, b, c];
  assert.equal(upOf(a, all), null);
  assert.equal(upOf(b, all), null);
  // One that names a table of such a ring hangs under it all the same.
  assert.deepEqual(upOf(c, all), { table: 'a', field: 'a' });
});

test('a node of a tree is folded by its project, its top and its record', () => {
  assert.equal(nodeFold('life', 'years'), 'related:life:years');
  assert.equal(nodeFold('life', 'years', 'life-years:2026'), 'related:life:years:life-years:2026');
  assert.equal(oneCalled('quarters'), 'quarter');
  assert.equal(oneCalled('news'), 'new');
});

test('a table beside the one the tree goes down by is linked to it; the levels are not', () => {
  // LifeOS's goals name a month, beside the weeks that do.
  const goals: Linked = { name: 'goals', store: 'records', fields: [text('title'), names('month', 'months')] };
  const all = [...periods, goals];
  assert.equal(isBeside('goals', all), true);
  for (const level of ['years', 'quarters', 'months', 'weeks', 'days']) assert.equal(isBeside(level, all), false, level);
  // Alone under its table, a table is the way down, not beside it.
  assert.equal(isBeside('weeks', periods), false);
  // One that hangs more under it is a level of its own, beside or not.
  const steps: Linked = { name: 'steps', store: 'records', fields: [text('title'), names('goal', 'goals')] };
  assert.equal(isBeside('goals', [...all, steps]), false);
  // A linked table does not change what the tree is called.
  assert.equal(treeCalled('years', all), treeCalled('years', periods));
});

