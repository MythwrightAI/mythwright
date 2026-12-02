import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { MOST_RULES, nextTint, PLAIN, ruleMoved, ruleSaid, rulesKept, tintClass, tinter, TINTS, tintsSaid, whereSaid } from './tinting.ts';
import type { Colouring } from './tinting.ts';
import type { Field, Row } from './table.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of }) as unknown as Field;
const FIELDS = [field('title', 'text'), field('seconds', 'number'), field('result', 'choice', ['passed', 'failed']), field('host', 'text')];
const reader = { now: Date.UTC(2026, 11, 2, 12), zone: 'UTC', me: 'ada' };
const say = (_: string, thing: string) => thing;
let number = 0;
const row = (data: Record<string, unknown>): Row => ({ id: `r${++number}`, number, data, position: number, created: reader.now - 3_600_000, updated: reader.now }) as Row;

const failed: Colouring = { field: 'result', is: 'any', value: ['failed'], colour: 'red' };
const slow: Colouring = { field: 'seconds', is: 'gt', value: 300, colour: 'amber', cell: 'seconds' };

test('a row that meets a rule is coloured by it, and says by which rule', () => {
  const tint = tinter([failed, slow], FIELDS, reader, say)!;
  const broke = tint(row({ title: 'a', seconds: 12, result: 'failed' }));
  assert.equal(broke.row?.colour, 'red');
  assert.equal(broke.row?.said, 'Row coloured red: Result is failed');
  assert.deepEqual(broke.cells, {});
  const long = tint(row({ title: 'b', seconds: 400, result: 'passed' }));
  assert.equal(long.row, null);
  assert.equal(long.cells.seconds?.colour, 'amber');
  assert.equal(long.cells.seconds?.said, 'Seconds coloured amber: Seconds > 300');
  // Both: the row red and its cell amber over it.
  const both = tint(row({ title: 'c', seconds: 900, result: 'failed' }));
  assert.equal(both.row?.colour, 'red');
  assert.equal(both.cells.seconds?.colour, 'amber');
});

test('the first rule a row meets colours it, and a later one that it meets too does not', () => {
  const second: Colouring = { field: 'seconds', is: 'gt', value: 10, colour: 'blue' };
  const one = row({ seconds: 400, result: 'failed' });
  assert.equal(tinter([failed, second], FIELDS, reader, say)!(one).row?.colour, 'red');
  assert.equal(tinter([second, failed], FIELDS, reader, say)!(one).row?.colour, 'blue', 'the order is what decides');
  // Of rules that colour the same cell, the first it meets; another cell is coloured by its own.
  const cellFirst: Colouring = { field: 'seconds', is: 'gt', value: 100, colour: 'green', cell: 'seconds' };
  const host: Colouring = { field: 'host', is: 'contains', value: 'ci', colour: 'purple', cell: 'host' };
  const tinted = tinter([cellFirst, slow, host], FIELDS, reader, say)!(row({ seconds: 400, host: 'ci-3' }));
  assert.equal(tinted.cells.seconds?.colour, 'green');
  assert.equal(tinted.cells.host?.colour, 'purple');
  // A row meeting no rule but a later one is coloured by that one.
  assert.equal(tinter([failed, second], FIELDS, reader, say)!(row({ seconds: 20, result: 'passed' })).row?.colour, 'blue');
});

test('a row nothing colours is the one plain answer, and each row is worked out once', () => {
  const tint = tinter([failed], FIELDS, reader, say)!;
  const plain = row({ result: 'passed' });
  assert.equal(tint(plain), PLAIN);
  const broke = row({ result: 'failed' });
  assert.equal(tint(broke), tint(broke), 'the same answer for the same row, not worked out again');
  assert.notEqual(tint({ ...broke }), tint(broke), 'a row read again is worked out again');
});

test('a rule given nothing to go by, of a column or cell that is not there or of no colour, colours nothing', () => {
  assert.equal(tinter([], FIELDS, reader, say), null);
  assert.equal(tinter(null, FIELDS, reader, say), null);
  const none = [{ field: 'result', is: 'any', colour: 'red' }, { field: 'gone', is: 'filled', colour: 'red' }, { ...failed, colour: 'orange' }, { ...failed, cell: 'gone' }];
  assert.equal(tinter(none, FIELDS, reader, say), null);
  // Unlike a filter's, an empty rule does not hold for every row: it colours none.
  assert.equal(tinter([{ field: 'seconds', is: 'gt', colour: 'red' }, failed], FIELDS, reader, say)!(row({ seconds: 5, result: 'passed' })), PLAIN);
});

test('what every row has is a column to colour by: rows made within the last day', () => {
  const made: Colouring = { field: 'created', is: 'since', value: 'day', colour: 'blue' };
  const tint = tinter([made], FIELDS, reader, say)!;
  assert.equal(tint(row({})).row?.colour, 'blue');
  assert.equal(tint({ ...row({}), created: reader.now - 3 * 86_400_000 }).row, null);
});

test('a rule is said in words: is for one thing, is any of for several, the cell it colours', () => {
  assert.equal(ruleSaid(failed, FIELDS, say), 'Result is failed');
  assert.equal(ruleSaid({ ...failed, value: ['failed', 'passed'] }, FIELDS, say), 'Result is any of failed, passed');
  assert.equal(ruleSaid({ field: 'result', is: 'any' }, FIELDS, say), 'Result is any of…');
  assert.equal(ruleSaid({ field: 'host', is: 'empty' }, FIELDS, say), 'Host is empty');
  assert.equal(whereSaid(failed, FIELDS), 'Whole row');
  assert.equal(whereSaid(slow, FIELDS), 'Seconds cell');
  // A line or a card says its row's rule, then those of the cells it shows, and none of a cell it does not show.
  const both = tinter([failed, slow], FIELDS, reader, say)!(row({ seconds: 900, result: 'failed' }));
  assert.equal(tintsSaid(both, ['seconds']), 'Row coloured red: Result is failed. Seconds coloured amber: Seconds > 300');
  assert.equal(tintsSaid(both), 'Row coloured red: Result is failed');
  assert.equal(tintsSaid(PLAIN, ['seconds']), '');
  assert.equal(tintClass(null, 'row'), undefined);
  assert.equal(tintClass({ colour: 'red', said: '' }, 'row'), 'tinted tint-red');
  assert.equal(tintClass({ colour: 'amber', said: '' }, 'cell'), 'tinted-cell tint-amber');
});

test('rules are moved, carried where their columns still are, and a new one is given a colour not yet used', () => {
  const host: Colouring = { field: 'host', is: 'filled', colour: 'blue' };
  assert.deepEqual(ruleMoved([failed, slow, host], 2, 0), [host, failed, slow]);
  assert.deepEqual(ruleMoved([failed, slow, host], 0, 9), [slow, host, failed]);
  assert.deepEqual(rulesKept([failed, slow, host], (name) => name !== 'host'), [failed, slow]);
  assert.deepEqual(rulesKept([{ ...failed, cell: 'host' }], (name) => name !== 'host'), null);
  assert.equal(nextTint([]), 'amber');
  assert.equal(nextTint([{ ...failed, colour: 'amber' }]), 'green');
  assert.equal(nextTint(TINTS.map((colour) => ({ ...failed, colour }))), 'red');
});

test('the colours and how many rules a view keeps are the daemon’s, and none of them is the accent', () => {
  const rust = readFileSync(new URL('../../crates/typed/src/coloured.rs', import.meta.url), 'utf8');
  const said = /pub const TINTS: &\[&str\] = &\[([^\]]*)\]/.exec(rust)?.[1] ?? '';
  assert.deepEqual([...said.matchAll(/"([a-z]+)"/g)].map((one) => one[1]), [...TINTS]);
  assert.equal(Number(/pub const MOST: usize = (\d+)/.exec(rust)?.[1]), MOST_RULES);
  assert.ok(!(TINTS as readonly string[]).includes('accent'));
  const css = readFileSync(new URL('./tints.css', import.meta.url), 'utf8');
  for (const colour of TINTS) assert.ok(css.includes(`.tint-${colour} `), `tints.css draws ${colour}`);
  assert.ok(!css.includes('--accent'), 'no tint is the accent');
});
