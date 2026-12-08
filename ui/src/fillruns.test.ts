import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ACTS, ADDED, CHANGED, FEW, FROM, heldIn, KEPT, NOTHING, OWN, REMOVED, ROUND, WHEN, WROTE, actOf, beforeOf, folded, ownFields, quietWords, roundOf, runFields, runRows, runWidths, sourceOf, titleOf, underRound } from './fillruns.ts';
import type { RoundRead, Written } from './fillruns.ts';
import type { Field } from './table.ts';

const field = (name: string, kind = 'text'): Field => ({ name, kind, of: [], required: false });
const BUILDS = [field('name'), field('seconds', 'number'), field('result', 'choice'), field('branch'), field('actions', 'button')];

const round = (run: string, wrote: Written[] | undefined, more: Partial<RoundRead> = {}): RoundRead => ({
  run,
  at: 1000,
  status: 'ok',
  added: wrote?.filter((one) => one.was === 'added').length ?? 0,
  changed: wrote?.filter((one) => one.was === 'changed').length ?? 0,
  removed: wrote?.filter((one) => one.was === 'removed').length ?? 0,
  refused: 0,
  wrote,
  from: { who: 'Ada (with the key builder)', from: 'build.sh' } as RoundRead['from'],
  ...more,
});
const added = (name: string): Written => ({ id: `shop-builds-${name}`, was: 'added', values: { name, seconds: 1 } });

test('the filled table’s own columns stand first, the one its rows are called by first, then when, what, the source and Diff and Run', () => {
  const fields = runFields(BUILDS);
  assert.deepEqual(fields.map((one) => one.name), ['name', 'seconds', 'result', WHEN, WROTE, FROM, ACTS]);
  assert.equal(ownFields(BUILDS).length, OWN);
  assert.equal(titleOf(BUILDS), 'name');
  // The columns the rounds wrote values in stand first among the rest, in the table's order.
  assert.deepEqual(ownFields(BUILDS, new Set(['branch', 'result'])).map((one) => one.name), ['name', 'result', 'branch']);
  assert.deepEqual([...heldIn([round('r1', [{ id: 'x', was: 'added', values: { name: 'a', branch: 'main', result: '' } }])])], ['name', 'branch']);
  // A table not read yet is still a table of something: a title.
  assert.deepEqual(ownFields(null).map((one) => one.name), ['title']);
  const acts = fields.at(-1)!.button;
  assert.deepEqual(Array.isArray(acts) ? acts.map((one) => one.label) : null, ['Diff', 'Run']);
  assert.deepEqual([actOf(1), actOf(2)], ['diff', 'run']);
  // Narrower than a table's own, the rows' own values first, so that as much of a round as fits is seen in a drawer.
  assert.deepEqual(runWidths(BUILDS), { name: 120, seconds: 84, result: 84, [WHEN]: 84, [WROTE]: 96, [FROM]: 150 });
});

test('a round that wrote one row is that row; one that wrote several is its own line with them under it', () => {
  const rows = runRows([round('r2', [added('a')]), round('r1', [added('b'), added('c')])], new Set(), 'name');
  assert.deepEqual(rows.map((one) => [one.data.name, one.data[WROTE], underRound(one)]), [
    ['a', ADDED, null],
    ['2 rows', ROUND, null],
    ['b', ADDED, 'r1'],
    ['c', ADDED, 'r1'],
  ]);
  assert.equal(rows[0]!.data[FROM], 'the key builder, from build.sh');
  assert.equal(rows[0]!.data[WHEN], 1000);
  assert.deepEqual(rows.map(roundOf), ['r2', 'r1', 'r1', 'r1']);
});

test('past a few rows a round’s rows are folded under a line that says how many more, which opened shows them all', () => {
  const many = round('r1', ['a', 'b', 'c', 'd', 'e', 'f'].map(added));
  const shut = runRows([many], new Set(), 'name');
  assert.equal(shut.length, 1 + FEW + 1);
  assert.deepEqual([shut.at(-1)!.data.name, folded(shut.at(-1)!), roundOf(shut.at(-1)!)], ['3 more rows of this round', true, 'r1']);
  const open = runRows([many], new Set(['r1']), 'name');
  assert.deepEqual(open.map((one) => one.data.name), ['6 rows', 'a', 'b', 'c', 'd', 'e', 'f']);
  // One past a few is shown, not folded under a line of its own.
  assert.equal(runRows([round('r1', ['a', 'b', 'c', 'd'].map(added))], new Set(), 'name').length, 5);
});

test('a row changed says what it is now, and what it was before is found for the cell', () => {
  const changed: Written = { id: 'shop-builds-1', was: 'changed', values: { name: 'cli', seconds: 60 }, before: { seconds: 201 } };
  const rounds = [round('r1', [changed])];
  const [row] = runRows(rounds, new Set(), 'name');
  assert.deepEqual([row!.data.name, row!.data.seconds, row!.data[WROTE]], ['cli', 60, CHANGED]);
  assert.deepEqual(beforeOf(rounds, row!), { seconds: 201 });
  // A row added has nothing before.
  const fresh = [round('r2', [added('a')])];
  assert.equal(beforeOf(fresh, runRows(fresh, new Set(), 'name')[0]!), null);
});

test('a row removed is called by its key, or its id where it had none', () => {
  const rows = runRows([round('r1', [{ id: 'shop-builds-3', was: 'removed', key: 'cli' }, { id: 'shop-builds-4', was: 'removed' }])], new Set(), 'name');
  assert.deepEqual(rows.slice(1).map((one) => [one.data.name, one.data[WROTE]]), [['cli', REMOVED], ['shop-builds-4', REMOVED]]);
});

test('a round that wrote nothing, failed, or is not the reader’s is one quiet line saying so', () => {
  const rows = runRows(
    [
      round('r4', [], {}),
      round('r3', [], { none: 'the event said no build' }),
      round('r2', undefined, { status: 'failed', error: 'no table' }),
      round('r1', undefined, { kept_from: true }),
    ],
    new Set(),
    'name',
  );
  assert.deepEqual(rows.map((one) => [one.data.name, one.data[WROTE]]), [
    ['Nothing changed', NOTHING],
    ['Nothing written: the event said no build', NOTHING],
    ['Failed: no table', 'Failed'],
    ['What this round wrote is not yours to read', KEPT],
  ]);
  // One that keeps no history says its counts.
  assert.match(quietWords({ ...round('r0', [], { unkept: true }), added: 2 }), /^\+2 added .* keeps no history/);
});

test('a round begun by itself or by Sync now says what began it as its source, and one somebody said who and from where', () => {
  assert.equal(sourceOf({ from: null, began: 'watch' }), 'As the file changed');
  assert.equal(sourceOf({ from: null, began: 'at', late: '1' }), 'At its time of day, late');
  assert.equal(sourceOf({ from: null, began: 'asked' }), 'Sync now');
  assert.equal(sourceOf({ from: { who: 'Ada (with the key builder)', from: 'build.sh' } as RoundRead['from'], began: null }), 'the key builder, from build.sh');
  assert.equal(sourceOf({ from: null, began: null }), '');
  const rows = runRows([round('r1', [added('a')], { from: null, began: 'watch' })], new Set(), 'name');
  assert.equal(rows[0]!.data[FROM], 'As the file changed');
});
