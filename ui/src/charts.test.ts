import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chartKey, choiceOf, columnOf, columnsOf, countable, counted, extentOf, guessed, headingUnit, keptOf, numberOf, plotted, said, scaleOf, shareOf, tickSaid, toldApart, unplaced } from './charts.ts';

test('a cell is read as a number as people write one, with the unit written beside it', () => {
  const cases: [string, { value: number; unit: string } | null][] = [
    ['179,632', { value: 179632, unit: '' }],
    ['0.52', { value: 0.52, unit: '' }],
    ['0.52%', { value: 0.52, unit: '%' }],
    ['5.14 %', { value: 5.14, unit: '%' }],
    ['958 ms', { value: 958, unit: 'ms' }],
    ['1,303 / s', { value: 1303, unit: '/ s' }],
    ['-3.5', { value: -3.5, unit: '' }],
    ['−12', { value: -12, unit: '' }],
    ['$12.50', { value: 12.5, unit: '$' }],
    ['1.2k', { value: 1200, unit: '' }],
    ['3M users', { value: 3e6, unit: 'users' }],
    ['~40 s', { value: 40, unit: 's' }],
    ['.5', { value: 0.5, unit: '' }],
    ['12\u202f345', { value: 12345, unit: '' }],
    ['v1.2', null],
    ['10–20', { value: 15, unit: '' }],
    ['~20–100 µs', { value: 60, unit: 'µs' }],
    ['~80–150 ms', { value: 115, unit: 'ms' }],
    ['5 to 10 GB', { value: 7.5, unit: 'GB' }],
    ['20,000–100,000×', { value: 60000, unit: '×' }],
    ['3 - 5', { value: 4, unit: '' }],
    ['10 ms–2 s', null],
    ['2026-11-30', null],
    ['12 / 15', null],
    ['three', null],
    ['1.2.3', null],
    ['', null],
    ['4 of the eight were slower than the rest', null],
  ];
  for (const [text, wanted] of cases) assert.deepEqual(numberOf(text), wanted, text);
});

test('a column of times said with a tilde, as ranges and in mixed units is one column of numbers', () => {
  const column = columnOf('Time', ['~1 ns', '~4 ns', '~100 ns', '~20–100 µs', '~0.5 ms', '~0.2–1 ms', '~80–150 ms']);
  assert.equal(column.numeric, true);
  assert.equal(column.unit, 'ns');
  assert.deepEqual(column.values.map((one) => Math.round(one!)), [1, 4, 100, 60000, 500000, 600000, 115000000]);
  const relative = columnOf('Relative to an L1 hit', ['1×', '4×', '100×', '20,000–100,000×', '500,000×', '—', '—']);
  assert.equal(relative.numeric, true);
  assert.deepEqual(relative.values, [1, 4, 100, 60000, 500000, null, null]);
});

test('a heading says the unit of its column where it is in brackets or a percent sign at its end', () => {
  assert.equal(headingUnit('Latency (ms)'), 'ms');
  assert.equal(headingUnit('Size [MB]'), 'MB');
  assert.equal(headingUnit('Dropped %'), '%');
  assert.equal(headingUnit('Dropped'), '');
  assert.equal(headingUnit('Notes (and why they matter to anyone at all)'), '');
});

test('a column is numbers where every cell that says something is one, and a dash or an empty cell says nothing', () => {
  const dropped = columnOf('Dropped %', ['0.52', '0.65', '—', '0.08']);
  assert.equal(dropped.numeric, true);
  assert.equal(dropped.unit, '%');
  assert.deepEqual(dropped.values, [0.52, 0.65, null, 0.08]);
  assert.equal(columnOf('Strategy', ['Round robin', 'Least load']).numeric, false);
  assert.equal(columnOf('Mixed', ['12', 'some']).numeric, false);
  assert.equal(columnOf('Nothing', ['', '-']).numeric, false);
});

test('times and sizes in units of one kind are brought to the unit most of the column uses, and units of different kinds are no measure', () => {
  const time = columnOf('p99', ['958 ms', '1.2 s', '40 ms']);
  assert.equal(time.numeric, true);
  assert.equal(time.unit, 'ms');
  assert.deepEqual(time.values, [958, 1200, 40]);
  const size = columnOf('Size', ['1 GB', '512 MB', '2 GB']);
  assert.equal(size.unit, 'GB');
  assert.deepEqual(size.values, [1, 0.512, 2]);
  assert.equal(columnOf('Odd', ['12 ms', '3 GB']).numeric, false);
  // A unit with spaces about its slash is the same unit without them.
  assert.equal(columnOf('Rate', ['1,303 / s', '900/s']).unit, '/ s');
});

const STRATEGIES = columnsOf(
  ['Strategy', 'Throughput', 'p99', 'Dropped %'],
  [
    ['Round robin', '1,303 / s', '958 ms', '0.52'],
    ['Random', '1,250 / s', '1,020 ms', '0.65'],
    ['Least load', '1,410 / s', '611 ms', '0.08'],
    ['Two choices', '1,402 / s', '640 ms', '0.08'],
  ],
);

test('a table is first drawn as bars along its first column of words, with every column of numbers a series', () => {
  assert.deepEqual(guessed(STRATEGIES), { kind: 'bars', x: 'Strategy', series: ['Throughput', 'p99', 'Dropped %'], log: false, count: false });
  const years = columnsOf(['Year', 'Sales'], [['2023', '10'], ['2024', '14'], ['2025', '19']]);
  assert.deepEqual(guessed(years), { kind: 'lines', x: 'Year', series: ['Sales'], log: false, count: false });
  const points = columnsOf(['Size', 'Time'], [['30', '1'], ['10', '2'], ['20', '3']]);
  assert.equal(guessed(points).kind, 'scatter');
});

test('series in different units are drawn as panels side by side, one per unit, and series of one unit share one', () => {
  const plot = plotted(STRATEGIES, guessed(STRATEGIES));
  assert.equal(plot.axis, 'Strategy');
  assert.deepEqual(plot.labels, ['Round robin', 'Random', 'Least load', 'Two choices']);
  assert.equal(plot.xs, null);
  assert.deepEqual(
    plot.panels.map((panel) => [panel.unit, panel.series.map((one) => one.name)]),
    [['/ s', ['Throughput']], ['ms', ['p99']], ['%', ['Dropped %']]],
  );
  assert.deepEqual(plot.panels[2]!.series[0]!.values, [0.52, 0.65, 0.08, 0.08]);
  assert.deepEqual(plot.panels[0]!.series[0]!.texts, ['1,303 / s', '1,250 / s', '1,410 / s', '1,402 / s']);
  const same = columnsOf(['Day', 'In', 'Out'], [['Mon', '3', '4'], ['Tue', '5', '1']]);
  assert.deepEqual(plotted(same, guessed(same)).panels.map((panel) => panel.series.length), [2]);
});

test('a series keeps the colour of its column whichever others are drawn beside it', () => {
  const plot = plotted(STRATEGIES, { kind: 'bars', x: 'Strategy', series: ['Dropped %'], log: false, count: false });
  assert.equal(plot.panels[0]!.series[0]!.slot, 2);
});

test('lines over a column of numbers are placed by those numbers, in their order', () => {
  const columns = columnsOf(['Load', 'p99'], [['30', '9'], ['10', '2'], ['20', '5']]);
  const plot = plotted(columns, { kind: 'lines', x: 'Load', series: ['p99'], log: false, count: false });
  assert.deepEqual(plot.xs, [10, 20, 30]);
  assert.deepEqual(plot.panels[0]!.series[0]!.values, [2, 5, 9]);
  // As bars they are places along the axis, in the order the rows were written.
  assert.equal(plotted(columns, { kind: 'bars', x: 'Load', series: ['p99'], log: false, count: false }).xs, null);
});

test("a table's rows are counted by a column of words, each of a choice's values a bar even where nothing chose it", () => {
  const status = { ...columnOf('Status', ['doing', 'todo', 'doing', 'done', 'doing']), kind: 'choice' as const, order: ['todo', 'doing', 'review', 'done'] };
  const points = columnOf('Points', ['5', '9', '12', '3', '1']);
  const rows = counted([status, points], 'Status');
  assert.deepEqual(rows[0]!.texts, ['todo', 'doing', 'review', 'done']);
  assert.deepEqual(rows[1]!.values, [1, 3, 0, 1]);
  assert.equal(rows[2]!.name, 'Sum of Points');
  assert.deepEqual(rows[2]!.values, [9, 18, 0, 3]);
  const guess = guessed([status, points]);
  assert.deepEqual(guess, { kind: 'bars', x: 'Status', series: ['Rows'], log: false, count: true });
  assert.deepEqual(plotted([status, points], guess).panels[0]!.series[0]!.values, [1, 3, 0, 1]);
});

test("rows counted by a list are counted under each of its values, a row in each it holds, each with its share of every row", () => {
  const labels = { ...columnOf('Labels', ['bug, ui', 'bug', '', 'ui, docs, ui']), kind: 'list' as const, lists: [['bug', 'ui'], ['bug'], [], ['ui', 'docs', 'ui']] };
  assert.equal(countable(labels), true);
  const rows = counted([labels], 'Labels');
  assert.deepEqual(rows[0]!.texts, ['bug', 'ui', '(none)', 'docs']);
  assert.deepEqual(rows[1]!.values, [2, 2, 1, 1]);
  const share = rows.find((one) => one.share)!;
  assert.equal(share.name, 'Share');
  assert.deepEqual(share.values, [50, 50, 25, 25]);
  assert.deepEqual(share.texts, ['50%', '50%', '25%', '25%']);
  // The share is drawn where it is chosen, never at first.
  assert.deepEqual(choiceOf({ x: 'Labels', count: true }, [labels]).series, ['Rows']);
});

test('rows are counted by a choice, a date or words some rows share, and never by a measure or by words each row has its own', () => {
  assert.equal(countable(columnOf('Team', ['red', 'blue', 'red'])), true);
  assert.equal(countable(columnOf('Strategy', ['Round robin', 'Random'])), false);
  assert.equal(countable(columnOf('Points', ['1', '1'])), false);
  assert.equal(countable({ ...columnOf('Status', ['todo']), kind: 'choice' }), true);
  assert.equal(countable(undefined), false);
});

test('rows counted by a date are in the order of their days, and those that say none come last', () => {
  const due = { ...columnOf('Due', ['2026-12-02', '', '2026-12-01', '2026-12-02']), kind: 'date' as const };
  assert.deepEqual(counted([due], 'Due')[0]!.texts, ['2026-12-01', '2026-12-02', '(none)']);
});

test('a choice kept for a table holds where its columns still are, and what names no column now is guessed again', () => {
  assert.deepEqual(choiceOf({ kind: 'lines', x: 'Strategy', series: ['p99', 'Gone'], log: true }, STRATEGIES), { kind: 'lines', x: 'Strategy', series: ['p99'], log: true, count: false });
  assert.deepEqual(choiceOf({ kind: 'pie', x: 'Nothing', series: 'all' }, STRATEGIES), guessed(STRATEGIES));
  assert.deepEqual(choiceOf(null, STRATEGIES), guessed(STRATEGIES));
  // What says nothing of how it is drawn (a table only shown as a chart) is the first guess, a project's choice counted.
  const status = { ...columnOf('Status', ['doing', 'todo']), kind: 'choice' as const, order: ['todo', 'doing'] };
  const counting = [status, columnOf('Points', ['5', '9'])];
  assert.deepEqual(choiceOf({}, counting), guessed(counting));
  assert.deepEqual(choiceOf({ shown: true }, counting).series, ['Rows']);
  // A scatter's x axis is numbers.
  assert.equal(choiceOf({ kind: 'scatter', x: 'Strategy' }, STRATEGIES).x, 'Throughput');
  // The x axis is never one of its own series.
  assert.deepEqual(choiceOf({ kind: 'scatter', x: 'Throughput', series: ['Throughput', 'p99'] }, STRATEGIES).series, ['p99']);
});

test('a stacked panel reaches as far as its stacks, and a log scale goes by what is above nothing', () => {
  const columns = columnsOf(['Day', 'A', 'B'], [['Mon', '3', '4'], ['Tue', '0', '1']]);
  const panel = plotted(columns, guessed(columns)).panels[0]!;
  assert.deepEqual(extentOf(panel, false, false), { lo: 0, hi: 4 });
  assert.deepEqual(extentOf(panel, true, false), { lo: 0, hi: 7 });
  assert.deepEqual(extentOf(panel, false, true), { lo: 1, hi: 4 });
  assert.equal(unplaced(plotted(columns, guessed(columns))), 1);
});

test('a scale is ruled at round values, and one of bars takes in zero', () => {
  assert.deepEqual(scaleOf(0.08, 0.65, { zero: true }), { min: 0, max: 0.8, ticks: [0, 0.2, 0.4, 0.6, 0.8], log: false });
  assert.deepEqual(scaleOf(611, 1020, { zero: true }).ticks, [0, 500, 1000, 1500]);
  assert.deepEqual(scaleOf(611, 1020).ticks, [600, 800, 1000, 1200]);
  assert.deepEqual(scaleOf(-3, 7, { zero: true }).ticks, [-5, 0, 5, 10]);
  assert.deepEqual(scaleOf(0.1, 0.3, { zero: true }).ticks, [0, 0.1, 0.2, 0.3]);
  // A single value still has a scale to stand on.
  assert.deepEqual(scaleOf(5, 5, { zero: true }).ticks, [0, 2, 4, 6]);
  assert.deepEqual(scaleOf(0, 0).ticks, [0, 0.5, 1]);
});

test('a log scale goes from a power of ten to a power of ten, ruled at 2 and 5 of each where it spans few', () => {
  assert.deepEqual(scaleOf(0.08, 0.65, { log: true }), { min: 0.01, max: 1, ticks: [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1], log: true });
  assert.deepEqual(scaleOf(3, 179632, { log: true }).ticks, [1, 10, 100, 1000, 10000, 100000, 1000000]);
  assert.deepEqual(scaleOf(100, 100, { log: true }).ticks, [100, 200, 500, 1000]);
});

test('where a value is along a scale, and that a log scale places nothing at zero or less', () => {
  const linear = scaleOf(0, 0.65, { zero: true });
  assert.equal(shareOf(linear, 0.4), 0.5);
  const log = scaleOf(1, 1000, { log: true });
  assert.ok(Math.abs(shareOf(log, 10)! - 1 / 3) < 1e-9);
  assert.equal(shareOf(log, 0), null);
});

test('a ruling says its values in full under ten thousand and short past that, with a percent sign where the unit is one', () => {
  const small = scaleOf(0, 0.65, { zero: true });
  assert.deepEqual(small.ticks.map((tick) => tickSaid(tick, small, '%')), ['0%', '0.2%', '0.4%', '0.6%', '0.8%']);
  const big = scaleOf(0, 179632, { zero: true });
  assert.deepEqual(big.ticks.map((tick) => tickSaid(tick, big)), ['0', '50K', '100K', '150K', '200K']);
  const mid = scaleOf(0, 1410, { zero: true });
  assert.deepEqual(mid.ticks.map((tick) => tickSaid(tick, mid)), ['0', '500', '1,000', '1,500']);
  const log = scaleOf(0.08, 0.65, { log: true });
  assert.equal(tickSaid(0.01, log), '0.01');
});

test('a counted number is said in its unit', () => {
  assert.equal(said(18, ''), '18');
  assert.equal(said(1.5, 'ms'), '1.5 ms');
  assert.equal(said(0.0123, ''), '0.0123');
  assert.equal(said(1303, '/ s'), '1,303 / s');
  assert.equal(said(0.6, '%'), '0.6%');
});

test("what a browser kept of a table's chart is read back, and a written table is kept by its headings", () => {
  assert.deepEqual(keptOf('{"shown":true,"kind":"lines"}'), { shown: true, kind: 'lines' });
  assert.deepEqual(keptOf('not kept'), {});
  assert.deepEqual(keptOf('[1]'), {});
  assert.deepEqual(keptOf(null), {});
  assert.equal(chartKey(['Strategy', 'Dropped %']), chartKey(['Strategy', 'Dropped %']));
  assert.notEqual(chartKey(['Strategy', 'Dropped %']), chartKey(['Strategy', 'Dropped']));
  assert.match(chartKey(['A']), /^client\.chart\.[0-9a-z]+$/);
});

test('labels of the x axis that repeat are told apart by the first other column that makes each different', () => {
  const columns = columnsOf(['Strategy', 'Setup', 'Servers', 'Dropped'], [
    ['Round robin', 'fixed', '16', '0.5%'],
    ['Round robin', 'autoscaling', '16', '0.1%'],
    ['Power of two', 'fixed', '16', '0.1%'],
  ]);
  const plot = plotted(columns, { ...choiceOf(null, columns), kind: 'bars', x: 'Strategy', series: ['Dropped'] });
  assert.deepEqual(plot.labels, ['Round robin · fixed', 'Round robin · autoscaling', 'Power of two · fixed']);
  // None repeat: as they are. None tells them apart: as they are too.
  assert.deepEqual(toldApart(['a', 'b'], [0, 1], []), ['a', 'b']);
  assert.deepEqual(toldApart(['a', 'a'], [0, 1], [columns[2]!]), ['a', 'a']);
});

test('bars along words are put in the order of their value, the highest first, where the chart says so', async () => {
  const { barsOrdered } = await import('./charts.ts');
  const series = [{ values: [3, 9, null, 9] }, { values: [1, 0, null, 2] }];
  assert.deepEqual(barsOrdered([0, 1, 2, 3], 'value', series), [3, 1, 0, 2], 'by all the series together, a place of none last, those alike as they were');
  assert.deepEqual(barsOrdered([0, 1, 2, 3], 'axis', series), [0, 1, 2, 3]);
});
