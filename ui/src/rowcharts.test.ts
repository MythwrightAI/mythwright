import assert from 'node:assert/strict';
import { test } from 'node:test';
import { guessed, plotted } from './charts.ts';
import { rowColumns } from './rowcharts.ts';
import type { Field, Row } from './table.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
const FIELDS = [field('title', 'text'), field('status', 'choice', ['todo', 'doing', 'done']), field('points', 'number'), field('due', 'date'), field('parent', 'record', ['stock']), field('took', 'text')];
const row = (number: number, data: Record<string, unknown>): Row => ({ id: `shop-stock-${number}`, number, data, position: number, created: 0, updated: 0 });
const ROWS = [
  row(1, { title: 'Crates', status: 'doing', points: 5, due: '2026-12-02T10:00:00Z', parent: 'shop-stock-2', took: '958 ms' }),
  row(2, { title: 'Shelving', status: 'todo', points: 9, due: '2026-12-01', took: '1.2 s' }),
  row(3, { title: 'Ladders', status: 'doing', points: '12', took: '40 ms' }),
];

test("a project's rows are a column a field, each as its kind says, and a field naming records is left out", () => {
  const columns = rowColumns(FIELDS, ROWS);
  assert.deepEqual(
    columns.map((one) => [one.name, one.kind, one.numeric]),
    [
      ['Title', 'text', false],
      ['Status', 'choice', false],
      ['Points', 'number', true],
      ['Due', 'date', false],
      ['Took', 'text', true],
    ],
  );
  assert.deepEqual(columns[2]!.values, [5, 9, 12]);
  assert.deepEqual(columns[3]!.texts, ['2026-12-02', '2026-12-01', '']);
  // A day with its time is placed at that time on the reader's clock, a day alone at its start (card 1093).
  const wall = Date.parse('2026-12-02T10:00:00Z') - new Date(Date.parse('2026-12-02T10:00:00Z')).getTimezoneOffset() * 60_000;
  assert.deepEqual([columns[3]!.times, columns[3]!.clocked], [[wall, Date.UTC(2026, 11, 1), null], true]);
  assert.deepEqual(columns[1]!.order, ['todo', 'doing', 'done']);
  assert.deepEqual(columns[4]!.values, [958, 1200, 40]);
});

test("a project's table is first drawn as a bar per choice, counting the rows that chose it", () => {
  const columns = rowColumns(FIELDS, ROWS);
  const choice = guessed(columns);
  assert.deepEqual(choice, { kind: 'bars', x: 'Status', series: ['Rows'], log: false, count: true });
  const plot = plotted(columns, choice);
  assert.deepEqual(plot.labels, ['todo', 'doing', 'done']);
  assert.deepEqual(plot.panels[0]!.series[0]!.values, [1, 2, 0]);
});

test('rows counted by a date are counted by their day, in order', () => {
  const columns = rowColumns(FIELDS, ROWS);
  const plot = plotted(columns, { kind: 'bars', x: 'Due', series: ['Rows'], log: false, count: true });
  assert.deepEqual(plot.labels, ['2026-12-01', '2026-12-02', '(none)']);
  assert.deepEqual(plot.panels[0]!.series[0]!.values, [1, 1, 1]);
});

test("a list is counted by each of its values, and a field naming records or somebody by what each is called where that is said", () => {
  const fields = [field('title', 'text'), field('labels', 'list'), field('kind', 'record', ['kinds']), field('assignee', 'actor')];
  const rows = [
    row(1, { title: 'Crates', labels: ['bug', 'ui', 'docs'], kind: 'shop-kinds-1', assignee: 'agent:worker' }),
    row(2, { title: 'Shelving', labels: ['bug'], kind: 'shop-kinds-2' }),
    row(3, { title: 'Ladders', labels: [], kind: 'shop-kinds-1', assignee: 'agent:worker' }),
  ];
  const names: Record<string, string> = { 'shop-kinds-1': 'Feature', 'shop-kinds-2': 'Fix', 'agent:worker': 'worker' };
  const columns = rowColumns(fields, rows, (_, thing) => names[thing] ?? thing);
  assert.deepEqual(
    columns.map((one) => [one.name, one.kind]),
    [
      ['Title', 'text'],
      ['Labels', 'list'],
      ['Kind', 'choice'],
      ['Assignee', 'choice'],
    ],
  );
  const labels = plotted(columns, { kind: 'bars', x: 'Labels', series: ['Rows'], log: false, count: true });
  assert.deepEqual(labels.labels, ['bug', 'ui', 'docs', '(none)']);
  assert.deepEqual(labels.panels[0]!.series[0]!.values, [2, 1, 1, 1]);
  const kinds = plotted(columns, { kind: 'bars', x: 'Kind', series: ['Rows'], log: false, count: true });
  assert.deepEqual(kinds.labels, ['Feature', 'Fix']);
  assert.deepEqual(kinds.panels[0]!.series[0]!.values, [2, 1]);
  assert.deepEqual(plotted(columns, { kind: 'bars', x: 'Assignee', series: ['Rows'], log: false, count: true }).labels, ['worker', '(none)']);
  // With nothing to say what a record is called, a field naming records is left out.
  assert.deepEqual(rowColumns(fields, rows).map((one) => one.name), ['Title', 'Labels', 'Assignee']);
});
