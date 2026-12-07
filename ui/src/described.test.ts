import assert from 'node:assert/strict';
import { test } from 'node:test';
import { plotted } from './charts.ts';
import { askedOf, chosenWords, fieldDescription, optionDescription, optionLabel, optionTitle } from './described.ts';
import { rowColumns } from './rowcharts.ts';
import type { Field, Row } from './table.ts';

const lane = (more: Partial<Field> = {}): Field => ({
  name: 'lane',
  kind: 'choice',
  of: ['a', 'b', 'c', 'd'],
  required: false,
  description: 'Which processors the run was held to',
  descriptions: { a: 'processors 0-7', c: 'processors 16-23' },
  labels: { c: 'Lane C' },
  ...more,
});

test('what somebody chose stands over what is declared, and chosen empty it says none', () => {
  assert.equal(fieldDescription(lane()), 'Which processors the run was held to');
  assert.equal(fieldDescription(lane({ description_chosen: 'Where it ran' })), 'Where it ran');
  assert.equal(fieldDescription(lane({ description_chosen: '' })), null);
  assert.equal(fieldDescription(lane({ description_chosen: null })), 'Which processors the run was held to');
  assert.equal(optionDescription(lane({ descriptions_chosen: { c: 'cores 16-23', a: '' } }), 'c'), 'cores 16-23');
  assert.equal(optionDescription(lane({ descriptions_chosen: { a: '' } }), 'a'), null);
  assert.equal(optionLabel(lane({ labels_chosen: { b: 'Lane B' } }), 'b'), 'Lane B');
  // A field kept before any of it says none.
  const plain: Field = { name: 'lane', kind: 'choice', of: ['a'], required: false };
  assert.deepEqual([fieldDescription(plain), optionDescription(plain, 'a'), optionLabel(plain, 'a'), optionTitle(plain, 'a')], [null, null, null, undefined]);
  assert.equal(fieldDescription(undefined), null);
});

test('an option hovered says its longer name and what it means, each where said', () => {
  assert.equal(optionTitle(lane(), 'c'), 'Lane C: processors 16-23');
  assert.equal(optionTitle(lane(), 'a'), 'processors 0-7');
  assert.equal(optionTitle(lane({ labels: { b: 'Lane B' } }), 'b'), 'Lane B');
  assert.equal(optionTitle(lane(), 'd'), undefined);
});

test('words typed as what is declared let the chosen ones go, and anything else is chosen, empty for none', () => {
  assert.equal(chosenWords(' Which processors ', 'Which processors'), null);
  assert.equal(chosenWords('', null), null);
  assert.equal(chosenWords('', 'Which processors'), '');
  assert.equal(chosenWords('Lane B', undefined), 'Lane B');
});

test('a form says the column’s description where it says no help, and of a choice each option’s words', () => {
  assert.deepEqual(askedOf(lane(), ''), { help: 'Which processors the run was held to', labels: { c: 'Lane C' }, descriptions: { a: 'processors 0-7', c: 'processors 16-23' } });
  assert.equal(askedOf(lane(), 'Pick one').help, 'Pick one');
  assert.deepEqual(askedOf({ name: 'notes', kind: 'text', of: [], required: false }, undefined), {});
});

test('a chart coloured by a choice says each value’s longer name and meaning in its legend', () => {
  const row = (number: number, data: Record<string, unknown>): Row => ({ id: `shop-runs-${number}`, number, data, position: number, created: 0, updated: 0 });
  const fields: Field[] = [{ name: 'seconds', kind: 'number', of: [], required: false }, { name: 'date', kind: 'date', of: [], required: false }, lane()];
  const rows = [row(1, { seconds: 30, date: '2026-12-01', lane: 'c' }), row(2, { seconds: 60, date: '2026-12-02', lane: 'a' })];
  const drawn = plotted(rowColumns(fields, rows), { kind: 'scatter', x: 'Date', series: ['Seconds'], log: false, count: false, colour: 'Lane' });
  const series = drawn.panels.flatMap((panel) => panel.series);
  const c = series.find((one) => one.name === 'c');
  assert.deepEqual([c?.label, c?.about], ['Lane C', 'Lane C: processors 16-23']);
  const a = series.find((one) => one.name === 'a');
  assert.deepEqual([a?.label, a?.about], [undefined, 'processors 0-7']);
});
