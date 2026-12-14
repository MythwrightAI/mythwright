import assert from 'node:assert/strict';
import { test } from 'node:test';
import { aboutOf, aboutThis, besideOf, counted, newNamed, newSaid, oneOf, rowWords, sitsApart, sitsBeside } from './sits.ts';
import type { Sat, Sitting } from './sits.ts';
import type { Field, Row } from './table.ts';

const text = (name: string, required = false): Field => ({ name, kind: 'text', of: [], required });
const table = (name: string, more: Partial<Sitting> = {}): Sitting => ({ name, fields: [text('title', true), text('column')], ...more });
const row = (table: string, number: number, data: Record<string, unknown>): Row => ({ id: `shop-${table}-${number}`, number, data, position: number, created: 0, updated: 0 });

const board = table('board');
const agents = table('agents', { beside: 'board' });
const stages = table('stages', { beside: 'board', about: 'column' });
const segments = table('segments', { beside: 'board' });
const notes = table('notes');

test('a table sits beside the one it names, where its project has that one', () => {
  const all = [board, agents, stages, segments, notes];
  assert.equal(sitsBeside(agents, all), 'board');
  assert.equal(sitsBeside(stages, all), 'board');
  // One that says nothing sits beside nothing, and so does the one others sit beside.
  assert.equal(sitsBeside(notes, all), null);
  assert.equal(sitsBeside(board, all), null);
  assert.equal(sitsBeside(table('old', { beside: null, about: null }), all), null);
});

test('a table that names one that is not there, or itself, sits beside nothing and is shown as any table is', () => {
  // A fleet's tables in a project whose board was never made, or has gone.
  assert.equal(sitsBeside(agents, [agents, stages]), null);
  assert.deepEqual(besideOf('board', [agents, stages]), []);
  const own = table('own', { beside: 'own' });
  assert.equal(sitsBeside(own, [board, own]), null);
});

test('tables that sit beside each other, each reached only from the other, are neither taken at their word', () => {
  const [a, b] = [table('a', { beside: 'b' }), table('b', { beside: 'a' })];
  assert.equal(sitsBeside(a, [a, b, board]), null);
  assert.equal(sitsBeside(b, [a, b, board]), null);
  // Nor a longer round; and one that sits beside a table of such a round is not reached either.
  const ring = [table('x', { beside: 'y' }), table('y', { beside: 'z' }), table('z', { beside: 'x' }), table('w', { beside: 'x' })];
  for (const one of ring) assert.equal(sitsBeside(one, ring), null, one.name);
  // A table beside one that itself sits beside another is reached from that one, which is reached from the last.
  const chain = [board, stages, table('steps', { beside: 'stages' })];
  assert.equal(sitsBeside(chain[2]!, chain), 'stages');
  assert.deepEqual(besideOf('stages', chain).map((one) => one.name), ['steps']);
  assert.deepEqual(besideOf('board', chain).map((one) => one.name), ['stages']);
});

test('what sits beside a table is listed by name, whatever order its tables were read in', () => {
  assert.deepEqual(besideOf('board', [stages, notes, segments, board, agents]).map((one) => one.name), ['agents', 'segments', 'stages']);
  assert.deepEqual(besideOf('notes', [stages, notes, segments, board, agents]), []);
});

test('a project\'s setting kept as a table beside its board is no table of the board\'s, and no line of its own either', () => {
  const visuals = table('page-visuals', { beside: 'board', model: 'page-visuals' });
  assert.deepEqual(besideOf('board', [stages, visuals, board, agents]).map((one) => one.name), ['agents', 'stages']);
  assert.equal(sitsBeside(visuals, [stages, visuals, board, agents]), 'board', 'beside the board, so no line under the project');
  const plain = table('page-visuals', { beside: 'board' });
  assert.deepEqual(besideOf('board', [plain, board]).map((one) => one.name), ['page-visuals'], 'a table of that name that is no setting is listed');
});

test('a project\'s pipelines that fill are no line of its own, board or no board, and no table of the board\'s (card 1190)', () => {
  const fills = table('fills', { beside: 'board', model: 'fill' });
  // Made with no fleet, the project has no board for it to sit beside: held by its model all the same.
  assert.equal(sitsApart(fills, [fills, notes]), true);
  assert.equal(sitsApart(fills, [board, stages, fills]), true);
  assert.deepEqual(besideOf('board', [board, stages, fills]).map((one) => one.name), ['stages']);
  // Any other table that names one that is not there is a line of its own, as before: reached, never lost.
  assert.equal(sitsApart(stages, [stages, fills]), false);
  assert.equal(sitsApart(table('fills', { beside: 'board' }), [notes]), false, 'a table of that name that keeps no pipelines is listed');
});

test('a row is about what its table\'s field says, and about what it is called where that says nothing', () => {
  assert.equal(aboutOf(stages, row('stages', 1, { title: 'work', column: 'ready' })), 'ready');
  // A cell never filled, emptied, or filled with spaces says nothing.
  assert.equal(aboutOf(stages, row('stages', 2, { title: 'review' })), 'review');
  assert.equal(aboutOf(stages, row('stages', 2, { title: 'review', column: '' })), 'review');
  assert.equal(aboutOf(stages, row('stages', 2, { title: 'review', column: '  ' })), 'review');
  // A table that says no field, or one it has not got, has rows that are about nothing.
  assert.equal(aboutOf(agents, row('agents', 1, { title: 'worker', column: 'ready' })), '');
  assert.equal(aboutOf(table('odd', { beside: 'board', about: 'lane' }), row('odd', 1, { title: 'ready' })), '');
});

test('a column\'s head is said the rows about it, a table at a time, each by what it is called', () => {
  const limits = table('limits', { beside: 'board', about: 'column' });
  const sat: Sat[] = [
    { table: agents, rows: [row('agents', 1, { title: 'ready' })] },
    { table: limits, rows: [row('limits', 2, { title: 'three waiting', column: 'ready' }), row('limits', 1, { title: 'done' })] },
    { table: stages, rows: [row('stages', 1, { title: 'work', column: 'ready' }), row('stages', 2, { title: 'review', column: 'review' }), row('stages', 3, { title: 'check', column: 'ready' })] },
  ];
  assert.deepEqual(aboutThis(sat, 'ready').map((one) => `${one.table}:${one.called}`), ['limits:three waiting', 'stages:work', 'stages:check']);
  assert.deepEqual(aboutThis(sat, 'review').map((one) => one.row.id), ['shop-stages-2']);
  assert.deepEqual(aboutThis(sat, 'done').map((one) => one.called), ['done']);
  // No row about a column says nothing of it; nor is anything about the column with no name.
  assert.deepEqual(aboutThis(sat, 'doing'), []);
  assert.deepEqual(aboutThis(sat, ''), []);
  // Rows that have not been read yet say nothing, and nothing fails.
  assert.deepEqual(aboutThis([{ table: stages, rows: null }], 'ready'), []);
});

test('how many rows a table has is said in its own words', () => {
  const ones: [string, string][] = [
    ['agents', 'agent'],
    ['stages', 'stage'],
    ['entries', 'entry'],
    ['contests', 'contest'],
    ['statuses', 'status'],
    ['boxes', 'box'],
    ['branches', 'branch'],
    ['wishes', 'wish'],
    ['classes', 'class'],
    ['actions', 'action'],
    ['segments', 'segment'],
    // What it cannot tell is a row: a word that is no plural, one that ends as no plural does, and one with no s.
    ['news', 'row'],
    ['status', 'row'],
    ['access', 'row'],
    ['staff', 'row'],
    ['s', 'row'],
  ];
  for (const [name, one] of ones) assert.equal(oneOf(name), one, name);
  assert.equal(counted('entries', [row('entries', 1, {}), row('entries', 2, {})]), '2 entries');
  assert.equal(counted('entries', [row('entries', 1, {})]), '1 entry');
  assert.equal(counted('boxes', []), 'no boxes yet');
  assert.equal(counted('staff', []), 'no rows yet');
  assert.equal(counted('agents', [row('agents', 1, {}), row('agents', 2, {})]), '2 agents');
  assert.equal(counted('stages', [row('stages', 1, {})]), '1 stage');
  assert.equal(counted('segments', []), 'no segments yet');
  assert.equal(counted('staff', [row('staff', 1, {})]), '1 row');
  assert.equal(counted('agents', null), '');
  // The team, called Team for people (card 1050), counts its rows by its own name, not as "teams".
  const team = { name: 'agents', title: 'Team', setting: 'team' };
  assert.equal(counted(team, [row('agents', 1, {}), row('agents', 2, {}), row('agents', 3, {})]), '3 agents');
  // Somebody's own word for it that is no plural is no word for one of its rows either (card 1291): its name's words stand.
  assert.equal(counted({ ...team, title_chosen: 'Crew' }, [row('agents', 1, {})]), '1 agent');
  assert.equal(counted({ ...team, title_chosen: 'Crew members' }, [row('agents', 1, {})]), '1 member');
});

test('what a table called something for people counts its rows by is the plural its title or its name ends in, never a word made plural', () => {
  // A case met in use: the A/B attempts and tests of a card, beside a table called by its name alone.
  const attempts = { name: 'entries', title: 'A/B attempts' };
  const rows = (many: number) => Array.from({ length: many }, (_, at) => row('entries', at + 1, {}));
  assert.equal(counted(attempts, rows(4)), '4 attempts');
  assert.equal(counted(attempts, rows(1)), '1 attempt');
  assert.equal(counted(attempts, []), 'no attempts yet');
  assert.equal(counted({ name: 'contests', title: 'A/B tests' }, rows(1)), '1 test');
  // Somebody's word stands over the blueprint's; a title that ends in a word for one goes by the name; one that is no word goes by the name.
  assert.equal(counted({ ...attempts, title_chosen: 'Tries' }, rows(2)), '2 tries');
  assert.equal(counted({ name: 'test-runs', title: 'Test run' }, rows(2)), '2 runs');
  assert.equal(counted({ name: 'boxes', title: 'Lunch box' }, rows(3)), '3 boxes');
  assert.equal(counted({ name: 'tallies', title: 'Daily tally' }, rows(1)), '1 tally');
  assert.equal(counted({ name: 'entries', title: 'Q3' }, rows(2)), '2 entries');
  assert.equal(counted({ name: 'staff', title: 'Our status' }, rows(2)), '2 rows');
  assert.equal(counted({ name: 'git', title: 'Git' }, rows(1)), '1 row', 'a title that is only its name says nothing of a row');
  assert.deepEqual(rowWords({ name: 'entries', title: 'A/B attempts' }), { one: 'attempt', many: 'attempts' });
});

test('a table whose words end in no plural counts its rows as rows, and no word is made plural by an s (card 1291)', () => {
  const rows = (many: number) => Array.from({ length: many }, (_, at) => row('bugs-found', at + 1, {}));
  // The owner's table: a pipeline called Bugs found filling bugs-found read `373 founds`.
  assert.equal(counted({ name: 'bugs-found', title: 'Bugs found' }, rows(373)), '373 rows');
  assert.equal(counted({ name: 'bugs-found', title: 'Bugs found' }, rows(1)), '1 row');
  assert.equal(counted({ name: 'bugs-found', title: 'Bugs found' }, []), 'no rows yet');
  assert.equal(counted({ name: 'stuff', title: 'Lost and found' }, rows(2)), '2 rows');
  assert.equal(counted({ name: 'inbox', title: 'Inbox' }, rows(2)), '2 rows');
  assert.equal(newNamed(rowWords({ name: 'bugs-found', title: 'Bugs found' }).one), 'New row');
  // The last word of a name of several is what its rows are called, where it is a plural.
  assert.deepEqual(rowWords({ name: 'test-runs' }), { one: 'run', many: 'runs' });
  assert.deepEqual(rowWords({ name: 'work_weeks', title: 'Work weeks' }), { one: 'week', many: 'weeks' });
  for (const [name, title] of [['bugs-found', 'Bugs found'], ['stuff', 'Lost and found'], ['git', 'Git'], ['test-runs', 'Test run'], ['boxes', 'Lunch box']] as const) {
    const { many } = rowWords({ name, title });
    assert.ok(many === 'rows' || name.split('-').includes(many) || title.toLowerCase().split(' ').includes(many), `${name}: ${many} is a word of its own`);
  }
});

test('a table called as its project is, or whose rows would be called so, counts its rows as rows (card 1112)', () => {
  const nephilim = ['nephilim', 'Nephilim'];
  assert.deepEqual(rowWords({ name: 'nephilim' }, nephilim), { one: 'row', many: 'rows' });
  assert.deepEqual(rowWords({ name: 'nephilim', title: 'Nephilim' }, nephilim), { one: 'row', many: 'rows' });
  // Called only what its project is, its title says nothing of its rows: they go by its name, where that says something.
  assert.deepEqual(rowWords({ name: 'table-1', title: 'nephilim' }, nephilim), { one: 'row', many: 'rows' });
  assert.deepEqual(rowWords({ name: 'characters', title: 'Nephilim' }, nephilim), { one: 'character', many: 'characters' });
  assert.equal(counted({ name: 'records', title: 'nephilim' }, [row('records', 1, {})], nephilim), '1 record');
  // A project of several words: called it whole, or by its last word, is no word for a row.
  assert.deepEqual(rowWords({ name: 'stuff', title: 'Corner shop' }, ['corner-shop', 'Corner shop']), { one: 'row', many: 'rows' });
  assert.deepEqual(rowWords({ name: 'shops' }, ['shops', 'Shops']), { one: 'row', many: 'rows' });
  // Another table of the project keeps its own words.
  assert.deepEqual(rowWords({ name: 'builds' }, nephilim), { one: 'build', many: 'builds' });
  assert.equal(newNamed(rowWords({ name: 'nephilim', title: 'nephilim' }, nephilim).one), 'New row');
});

test('a table\'s New button says New, and is called after what it makes for whoever hears or points at it (card 1313)', () => {
  assert.equal(newSaid(), 'New');
  assert.equal(newNamed(rowWords({ name: 'builds' }).one), 'New build');
  assert.equal(newNamed(rowWords({ name: 'tasks', title: 'Tasks' }).one), 'New task');
  assert.equal(newNamed(rowWords({ name: 'entries', title: 'A/B attempts' }).one), 'New attempt');
  assert.equal(newNamed(rowWords({ name: 'staff' }).one), 'New row');
  assert.equal(newNamed('document'), 'New document');
});
