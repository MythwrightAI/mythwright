import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NONE_SAID, beginsWith, holdsSaid, nameFor, offeredOf, projectFrom, standingOf } from './templates.ts';
import type { Template } from './templates.ts';

const one = (name: string, more: Partial<Template> = {}): Template => ({
  name,
  title: name,
  says: '',
  project: 'ask',
  offered: true,
  first: false,
  holds: [],
  shipped: true,
  changed: false,
  vouched: true,
  ...more,
});

test('the doors offer those offered that can be read, and begin on none unless one says first and may be used', () => {
  const all = [one('worker'), one('hidden', { offered: false }), one('broken', { unfit: 'it is not TOML' }), one('helper')];
  assert.deepEqual(offeredOf(all).map((t) => t.name), ['worker', 'helper']);
  assert.equal(beginsWith(all), '', 'none ships saying first');
  assert.equal(beginsWith([one('worker'), one('helper', { first: true })]), 'helper');
  assert.equal(beginsWith([one('helper', { first: true, vouched: false })]), '', 'not one changed since it was vouched for');
});

test('a template says how it stands, and none says nothing more than it holds nothing', () => {
  assert.equal(standingOf(one('worker')), '');
  assert.equal(standingOf(one('worker', { changed: true })), 'changed since it shipped');
  assert.equal(standingOf(one('mine', { shipped: false, changed: true })), 'this factory’s own');
  assert.equal(standingOf(one('worker', { changed: true, vouched: false })), 'changed since it was vouched for');
  assert.equal(holdsSaid(null), NONE_SAID);
  assert.equal(holdsSaid(one('maker', { holds: [] })), NONE_SAID);
  assert.match(holdsSaid(one('worker', { holds: ['board', 'records'] })), /^Holds board, records, from the template/);
  // A template that names groups in place of scopes says so (card 1065).
  assert.equal(holdsSaid(one('checker', { holds: [], groups: ['reviewers'] })), 'Holds nothing of its own. It is put in the groups reviewers, and holds what they hold besides.');
});

test('none and a template of no project begin on no project; one that asks, on the project in view', () => {
  assert.equal(projectFrom(null, 'shop'), '');
  assert.equal(projectFrom(one('maker', { project: 'none' }), 'shop'), '');
  assert.equal(projectFrom(one('worker'), 'shop'), 'shop');
});

test('a template is named after what it is offered as', () => {
  assert.equal(nameFor('Release reviewer'), 'release-reviewer');
  assert.equal(nameFor('  --Shop  Worker!! '), 'shop-worker');
});
