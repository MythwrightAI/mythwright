import assert from 'node:assert/strict';
import { test } from 'node:test';
import { shown } from './ordered.ts';
import { exactly, heldSaid, holding, holds, line, since, STAMPS, stampsOf, stampsShown, thingSaid, turned, valueOf, whoSaid } from './stamps.ts';
import type { Stamped } from './stamps.ts';
import { changed, goes, leavingOut, leftOut, sorted } from './table.ts';
import type { Field, View } from './table.ts';

const HOUR = 3_600_000;
const NOW = Date.UTC(2026, 10, 29, 12, 0);
const fields: Field[] = [{ name: 'title', kind: 'text', of: [], required: true }];
const row = (number: number, edited: number, by: string): Stamped => ({ id: `r-${number}`, number, data: { title: `Row ${number}` }, position: number, created: NOW - 100 * HOUR, updated: edited, created_by: 'user:ada', edited, edited_by: by });
const stamp = (name: string) => STAMPS.find((one) => one.name === name)!;

test('every row has the four under its own names but where a field of its table is called the same', () => {
  assert.deepEqual(stampsOf(fields).map((one) => one.name), ['created', 'created_by', 'edited', 'edited_by']);
  assert.deepEqual(stampsOf([...fields, { name: 'created', kind: 'date', of: [], required: false }]).map((one) => one.name), ['created_by', 'edited', 'edited_by']);
  assert.deepEqual(STAMPS.map((one) => one.label_chosen), ['Created', 'Created by', 'Last edited', 'Last edited by']);
});

test('a view that says nothing of them shows none, and one shows those it says, in their order', () => {
  const old: View = { name: 'board', kind: 'board', by: 'status' };
  assert.deepEqual(stampsShown(old, fields), []);
  assert.deepEqual(stampsShown({ ...old, stamps: ['edited', 'created'] }, fields).map((one) => one.name), ['created', 'edited'], 'in the order they are offered');
  assert.deepEqual(turned({ stamps: ['edited'] }, 'created_by', true), ['created_by', 'edited']);
  assert.deepEqual(turned({ stamps: ['edited'] }, 'edited', false), []);
  assert.deepEqual(turned({}, 'edited', true), ['edited'], 'turning one on says the view shows it');
});

test('what a row has is read from the row, and when it was last edited falls back to when it was last written', () => {
  const one = row(1, NOW - HOUR, 'key:k1');
  assert.equal(valueOf(one, stamp('edited')), NOW - HOUR);
  assert.equal(valueOf(one, stamp('edited_by')), 'key:k1');
  assert.equal(valueOf(one, stamp('created_by')), 'user:ada');
  assert.equal(valueOf({ ...one, edited: null }, stamp('edited')), NOW - HOUR, 'a row from before says when it was written');
  assert.equal(valueOf(one, fields[0]!), 'Row 1');
});

test('a time is said as how long ago, a quiet line on a card, and exactly in the reader zone on pointing', () => {
  assert.equal(since(NOW - 10_000, NOW), 'just now');
  assert.equal(since(NOW - 5 * 60_000, NOW), '5m ago');
  assert.equal(since(NOW - 2 * HOUR, NOW), '2h ago');
  assert.equal(since(NOW - 72 * HOUR, NOW), '3d ago');
  const named = (actor: string) => (actor === 'user:ada' ? 'Ada' : whoSaid(actor));
  assert.equal(line(stamp('edited'), NOW - 2 * HOUR, named, NOW), 'Updated 2h ago');
  assert.equal(line(stamp('created_by'), 'user:ada', named, NOW), 'Created by Ada');
  assert.equal(line(stamp('edited_by'), 'system', named, NOW), 'Edited by the factory');
  // A row a pipeline or a blueprint keeping its table wrote is the factory's bot's, for what wrote it, by the bot's name now.
  assert.equal(whoSaid('system:Build times', 'conductor'), 'conductor · Build times');
  assert.equal(whoSaid('system:Build times', 'foreman'), 'foreman · Build times', 'renamed, the bot is said by its new name');
  assert.equal(whoSaid('system:Build times', null), 'the factory · Build times', 'before the bot is read, the factory');
  assert.equal(whoSaid('conductor:shop', 'foreman'), 'shop foreman', "a project's conductor by its project and the bot, the project by its id where its name is not told");
  assert.equal(line(stamp('created'), null, named, NOW), null);
  assert.equal(exactly(NOW, { zone: 'UTC', hours: '24h' }), '29 Nov 2026, 12:00 UTC');
  assert.equal(exactly(NOW, { zone: 'America/Denver', hours: '12h' }), '29 Nov 2026, 5:00 AM MST');
});

test('a view held to when rows were last edited and by whom shows what the daemon would', () => {
  const rows = [row(1, NOW - HOUR, 'user:ada'), row(2, NOW - 30 * HOUR, 'user:ada'), row(3, NOW - 2 * HOUR, 'agent:worker')];
  assert.deepEqual(rows.filter((one) => holds(one, stamp('edited'), ['day'], 'user:ada', NOW)).map((one) => one.id), ['r-1', 'r-3']);
  assert.deepEqual(rows.filter((one) => holds(one, stamp('edited'), ['hour', 'week'], 'user:ada', NOW)).map((one) => one.id), ['r-1', 'r-2', 'r-3'], 'the furthest it says');
  assert.deepEqual(rows.filter((one) => holds(one, stamp('edited_by'), ['me'], 'user:ada', NOW)).map((one) => one.id), ['r-1', 'r-2']);
  assert.deepEqual(rows.filter((one) => holds(one, stamp('edited_by'), ['agent:worker'], 'user:ada', NOW)).map((one) => one.id), ['r-3']);
  assert.equal(shown(rows, { edited_by: ['agent:worker'] }, fields).length, 1, 'a board holds its cards in hand the same');
  assert.deepEqual(holding(stamp('edited'), rows, null).things, ['hour', 'day', 'week', 'month', 'quarter']);
  assert.deepEqual(holding(stamp('edited_by'), rows, null).things.slice(0, 1), ['me'], 'the reader first');
  assert.equal(thingSaid(stamp('edited'), 'day', whoSaid), 'in the last day');
  assert.equal(thingSaid(stamp('edited_by'), 'me', whoSaid), 'Me');
  assert.equal(heldSaid(stamp('edited'), ['day', 'hour'], whoSaid), 'Last edited in the last day');
  assert.equal(heldSaid(stamp('edited_by'), ['me'], whoSaid), 'Last edited by me');
});

test('rows held in hand are sorted by when they were last edited as the daemon sorts them', () => {
  const rows = [row(1, NOW - HOUR, 'user:ada'), row(2, NOW - 30 * HOUR, 'user:ada'), row(3, NOW - 2 * HOUR, 'agent:worker')];
  assert.deepEqual(sorted(rows, [...fields, ...STAMPS], { field: 'edited', down: true }).map((one) => one.id), ['r-1', 'r-3', 'r-2']);
  assert.deepEqual(sorted(rows, [...fields, ...STAMPS], { field: 'edited', down: false }).map((one) => one.id), ['r-2', 'r-3', 'r-1']);
});

test('what every row has is no field a view hides, and goes with the view whatever is changed of it', () => {
  const view: View = { name: 'rows', kind: 'table', by: null, stamps: ['edited'], hides: [], widths: { edited: 140 }, columns: ['edited', 'title'] };
  const all = [...fields, ...STAMPS];
  assert.deepEqual(leftOut(view, all), ['created', 'created_by', 'edited_by'], 'what it does not show is left out');
  assert.deepEqual(leavingOut(view, all, 'title', true), [], 'and never among what it hides');
  const carried = goes('table', fields, view);
  assert.deepEqual(carried.stamps, ['edited']);
  assert.deepEqual(carried.widths, { edited: 140 });
  assert.deepEqual(carried.columns, ['edited', 'title']);
  const saved = changed(fields, [view], 'rows', (now) => ({ name: now.name, kind: now.kind, only: { edited: ['day'] } }));
  assert.deepEqual(saved.stamps, ['edited'], 'a filter saved keeps what it shows');
  assert.deepEqual(saved.only, { edited: ['day'] }, 'and a hold on what every row has is kept');
  assert.equal(changed(fields, [{ name: 'old', kind: 'table', by: null }], 'old', (now) => ({ name: now.name, kind: now.kind })).stamps, null, 'a view that said nothing still says nothing');
});
