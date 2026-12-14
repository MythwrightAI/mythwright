import assert from 'node:assert/strict';
import { test } from 'node:test';
import { runningOf, teamCount, teamRole, teamRowOf, teamTitle } from './teamcount.ts';

const row = (id: string, data: Record<string, unknown>) => ({ id, data });

test('a team row that says no count asks for one, and one that says 0 for none', () => {
  assert.equal(teamCount(row('a', {})), 1);
  assert.equal(teamCount(row('a', { count: '' })), 1);
  assert.equal(teamCount(row('a', { count: 0 })), 0);
  assert.equal(teamCount(row('a', { count: 3 })), 3);
  assert.equal(teamCount(row('a', { count: 'many' })), 1);
});

test("a team row's role is what it says, else what it is called, else its id", () => {
  assert.equal(teamRole(row('a', { title: 'Workers', role: 'worker' })), 'worker');
  assert.equal(teamRole(row('a', { title: 'reviewer' })), 'reviewer');
  assert.equal(teamTitle(row('rec_1', {})), 'rec_1');
});

test("an agent's team row is the one of its role, and none where it has no role", () => {
  const rows = [row('a', { title: 'architect', role: 'architect' }), row('b', { title: 'worker', role: 'worker' })];
  assert.equal(teamRowOf(rows, 'worker')?.id, 'b');
  assert.equal(teamRowOf(rows, 'tutor'), null);
  assert.equal(teamRowOf(rows, undefined), null);
});

test("a row's agents running are those of its role in its project that are not stopped", () => {
  const worker = row('b', { title: 'worker', role: 'worker' });
  const agents = [
    { project: 'shop', role: 'worker', active: true },
    { project: 'shop', role: 'worker', active: false },
    { project: 'mill', role: 'worker', active: true },
    { project: 'shop', role: 'architect', active: true },
  ];
  assert.equal(runningOf(agents, 'shop', worker), 1);
});
