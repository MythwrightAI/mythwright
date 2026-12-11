import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MOST_COLOURS, passedOver, plotted, tonesOf } from './charts.ts';
import type { Column } from './charts.ts';
import { changedChart, chartColumns, chartGuess, choiceFor, heldFor, keptRange, latestFirst, saidOf } from './chartviews.ts';
import { STAMPS } from './stamps.ts';
import type { Field, Row } from './table.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
/** A table of builds as the insights blueprint keeps one: a day and the time it began, how long it took, its kind and result. */
const FIELDS = [field('title', 'text'), field('date', 'date'), field('began', 'text'), field('seconds', 'number'), field('kind', 'choice', ['build', 'check', 'install']), field('result', 'choice', ['passed', 'failed']), ...STAMPS];
const row = (number: number, data: Record<string, unknown>, created = 0): Row => ({ id: `shop-builds-${number}`, number, data, position: number, created, updated: created });
const ROWS = [
  row(1, { title: 'build cli', date: '2026-11-23', began: '6:00:00 PM CET', seconds: 201, kind: 'build', result: 'passed' }, Date.UTC(2026, 10, 23, 17)),
  row(2, { title: 'check all', date: '2026-11-23', began: '9:15:00 AM CET', seconds: 640, kind: 'check', result: 'failed' }),
  row(3, { title: 'build ui', date: '2026-11-24', began: '', seconds: 35, kind: 'build', result: 'passed' }),
  row(4, { title: 'install', date: '', began: '10:00', seconds: 12, kind: 'install', result: 'passed' }),
];
const at = (text: string) => Date.parse(`${text}Z`);

test('a chart reads a date joined with the time of day the view names as one time, and the time of day is no column of its own', () => {
  const columns = chartColumns(FIELDS, ROWS, { x: 'date', time: 'began' });
  const date = columns.find((one) => one.field === 'date')!;
  assert.deepEqual(date.times, [at('2026-11-23T18:00:00'), at('2026-11-23T09:15:00'), at('2026-11-24T00:00:00'), null]);
  assert.equal(date.clocked, true);
  assert.equal(columns.some((one) => one.field === 'began'), false);
  // Named by nothing, the day is its day alone, and the time of day a column of words.
  const plain = chartColumns(FIELDS, ROWS, null);
  assert.deepEqual(plain.find((one) => one.field === 'date')!.times, [at('2026-11-23T00:00:00'), at('2026-11-23T00:00:00'), at('2026-11-24T00:00:00'), null]);
  assert.equal(plain.some((one) => one.field === 'began'), true);
  // When a row was made is a time too, on the clock of where it is read.
  const created = chartColumns(FIELDS, ROWS, null, 60).find((one) => one.field === 'created')!;
  assert.deepEqual(created.times, [at('2026-11-23T18:00:00'), null, null, null]);
});

test("a chart over time places each row by its time, latest last, and says each as a person reads a time", () => {
  const columns = chartColumns(FIELDS, ROWS, { x: 'date', time: 'began' });
  const choice = choiceFor({ kind: 'scatter', x: 'date', time: 'began', y: ['seconds'] }, columns);
  const plot = plotted(columns, choice);
  assert.equal(plot.time, true);
  assert.deepEqual(plot.xs, [at('2026-11-23T09:15:00'), at('2026-11-23T18:00:00'), at('2026-11-24T00:00:00')]);
  assert.deepEqual(plot.labels, ['Nov 23, 2026, 9:15 AM', 'Nov 23, 2026, 6:00 PM', 'Nov 24, 2026, 12:00 AM']);
  // Each place is a row, which pressing it opens, and says the row's title first.
  assert.deepEqual(plot.rows, [1, 0, 2]);
  assert.deepEqual(plot.names, ['check all', 'build cli', 'build ui']);
  assert.deepEqual(plot.panels[0]!.series[0]!.values, [640, 201, 35]);
});

test('points coloured by a choice are a series of each value it has, in its declared order, with a colour and a legend line each', () => {
  const columns = chartColumns(FIELDS, ROWS, { x: 'date', time: 'began' });
  const plot = plotted(columns, choiceFor({ kind: 'scatter', x: 'date', time: 'began', y: ['seconds'], colour: 'kind' }, columns));
  const series = plot.panels[0]!.series;
  assert.deepEqual(series.map((one) => [one.name, one.tone, one.of]), [['build', 0, 'Seconds'], ['check', 1, 'Seconds']]);
  assert.deepEqual(series[0]!.values, [null, 201, 35]);
  assert.deepEqual(series[1]!.values, [640, null, null]);
  assert.equal(plot.colour, 'Kind');
  assert.deepEqual(plot.told, [{ name: 'Kind', texts: ['check', 'build', 'build'] }]);
  // Coloured by nothing, it is one series of the column.
  const plain = plotted(columns, choiceFor({ kind: 'scatter', x: 'date', time: 'began', y: ['seconds'] }, columns));
  assert.deepEqual(plain.panels[0]!.series.map((one) => [one.name, one.tone]), [['Seconds', undefined]]);
});

test('lines coloured by a column join each value’s own rows over time, passing over the others’ between them and broken only where one of its own says nothing', () => {
  const rows = [
    row(1, { title: 't1 daemon', date: '2026-12-01', seconds: 40, kind: 'build' }),
    row(2, { title: 't1 page', date: '2026-12-01', began: '1:00', seconds: 90, kind: 'check' }),
    row(3, { title: 't2 daemon', date: '2026-12-02', seconds: 42, kind: 'build' }),
    row(4, { title: 't2 page', date: '2026-12-02', began: '1:00', kind: 'check' }),
    row(5, { title: 't3 daemon', date: '2026-12-03', seconds: 39, kind: 'build' }),
    row(6, { title: 't3 page', date: '2026-12-03', began: '1:00', seconds: 80, kind: 'check' }),
  ];
  const columns = chartColumns(FIELDS, rows, { x: 'date', time: 'began' });
  const plot = plotted(columns, choiceFor({ kind: 'lines', x: 'date', time: 'began', y: ['seconds'], colour: 'kind' }, columns));
  const [build, check] = plot.panels[0]!.series;
  assert.deepEqual([build!.name, check!.name], ['build', 'check']);
  assert.deepEqual(build!.values, [40, null, 42, null, 39, null]);
  assert.deepEqual(build!.own, [true, false, true, false, true, false]);
  // Each line goes on over the other's rows, and the check's is broken where its row of Dec 2 says nothing.
  const joined = (one: typeof build) => one!.values.map((value, at) => (passedOver(one!, at) ? 'over' : value === null ? 'break' : 'point'));
  assert.deepEqual(joined(build), ['point', 'over', 'point', 'over', 'point', 'over']);
  assert.deepEqual(joined(check), ['over', 'point', 'over', 'break', 'over', 'point']);
  // Coloured by nothing, a line is one series, and passes over nothing.
  const plain = plotted(columns, choiceFor({ kind: 'lines', x: 'date', time: 'began', y: ['seconds'] }, columns)).panels[0]!.series[0]!;
  assert.equal(plain.own, undefined);
  assert.equal(passedOver(plain, 1), false);
});

test('a column of more values than there are colours gives the first their own and the rest are Other', () => {
  const texts = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', ''];
  const column: Column = { name: 'Lane', texts, values: texts.map(() => null), numeric: false, unit: '' };
  const tones = tonesOf(column);
  assert.equal(tones.other, true);
  assert.deepEqual(tones.names, ['a', 'b', 'c', 'd', 'e', 'f', 'Other']);
  assert.equal(tones.names.length, MOST_COLOURS);
  assert.deepEqual(texts.map((_, row) => tones.of(row)), [0, 1, 2, 3, 4, 5, 6, 6, 6, 6]);
  const few = tonesOf({ ...column, texts: ['b', '', 'a', 'b'], order: ['a', 'b', 'z'] });
  assert.deepEqual(few.names, ['a', 'b', '(none)'], 'declared first, none chosen left out, what says nothing last');
});

test('a value of words keeps its colour however its rows come, the declared first and the rest in the order of their words', () => {
  const column = (texts: string[], order?: string[]): Column => ({ name: 'Service', texts, values: texts.map(() => null), numeric: false, unit: '', ...(order ? { order } : {}) });
  // The same rows read newest first, one way and the other (card 1198): each value the same place, so the same colour.
  const one = tonesOf(column(['web', 'api', 'web', 'api']));
  const other = tonesOf(column(['api', 'web', 'api', 'web']));
  assert.deepEqual(one.names, ['api', 'web']);
  assert.deepEqual(other.names, ['api', 'web']);
  assert.deepEqual([one.of(0), one.of(1)], [1, 0]);
  assert.deepEqual([other.of(0), other.of(1)], [0, 1]);
  // Numbers in words by their value, case alike, and what says nothing last, however they come.
  assert.deepEqual(tonesOf(column(['t10', '', 't9', 'T1', 't2'])).names, ['T1', 't2', 't9', 't10', '(none)']);
  assert.deepEqual(tonesOf(column(['b', 'B', 'a'])).names, tonesOf(column(['a', 'B', 'b'])).names, 'words alike but for their case in one order either way');
  // A choice's options in the order it declares them, a value it does not declare after them in the order of its words.
  assert.deepEqual(tonesOf(column(['zeta', 'beta', 'stray', 'alpha', 'other'], ['zeta', 'alpha', 'beta'])).names, ['zeta', 'alpha', 'beta', 'other', 'stray']);
  // Past the colours, those first in order are named, whichever came first.
  const many = ['h', 'g', 'f', 'e', 'd', 'c', 'b', 'a'];
  assert.deepEqual(tonesOf(column(many)).names, ['a', 'b', 'c', 'd', 'e', 'f', 'Other']);
  assert.deepEqual(tonesOf(column([...many].reverse())).names, tonesOf(column(many)).names);
});

test('a chart view that says nothing is first drawn as points of a number over its date, coloured by its first choice', () => {
  const columns = chartColumns(FIELDS, ROWS, null);
  assert.deepEqual(chartGuess(columns), { kind: 'scatter', x: 'Date', series: ['Seconds'], log: false, count: false, colour: 'Kind' });
  assert.deepEqual(choiceFor(null, columns), chartGuess(columns));
  // With no date, as any table is first drawn: a bar per choice, counting its rows.
  const undated = chartColumns(FIELDS.filter((one) => one.kind !== 'date' && !one.stamp), ROWS, null);
  assert.equal(choiceFor(null, undated).kind, 'bars');
});

test('what a chart draws is kept by its fields, and a change is made over it as resolved', () => {
  const columns = chartColumns(FIELDS, ROWS, { x: 'date', time: 'began' });
  const choice = choiceFor({ kind: 'lines', x: 'date', time: 'began', y: ['seconds'], colour: 'result', log: true }, columns);
  assert.deepEqual(saidOf(choice, columns, 'began'), { kind: 'lines', x: 'date', time: 'began', y: ['seconds'], colour: 'result', log: true });
  // From nothing said, a change is made over the first guess.
  assert.deepEqual(changedChart(null, FIELDS, { colour: 'result' }), { kind: 'scatter', x: 'date', y: ['seconds'], colour: 'result' });
  assert.deepEqual(changedChart({ kind: 'scatter', x: 'date', time: 'began', y: ['seconds'] }, FIELDS, { colour: null }), { kind: 'scatter', x: 'date', time: 'began', y: ['seconds'] });
  // Another x axis lets go of the time of day and the count of the one before.
  assert.deepEqual(changedChart({ kind: 'bars', x: 'date', time: 'began', count: true }, FIELDS, { x: 'kind' }), { kind: 'bars', x: 'kind' });
  // Counted, it draws no column up its y axis, and colours nothing.
  assert.deepEqual(changedChart({ kind: 'bars', x: 'kind', y: ['seconds'], colour: 'result' }, FIELDS, { count: true }), { kind: 'bars', x: 'kind', count: true });
});

test('a chart of a table too large to read whole reads its latest rows by its x axis and the time of day after it', () => {
  assert.deepEqual(latestFirst({ x: 'date', time: 'began' }, FIELDS), [{ field: 'date', down: true }, { field: 'began', down: true }]);
  assert.deepEqual(latestFirst({ x: 'created' }, FIELDS), [{ field: 'created', down: true }]);
  assert.deepEqual(latestFirst({ x: 'kind' }, FIELDS), [], 'along no time, as the view sorts them');
});

test('the range a chart view holds its axes to is kept through every change of it, let go of with its x axis, and as nothing', () => {
  const held = { kind: 'scatter' as const, x: 'date', time: 'began', y: ['seconds'], y_from: 75, y_to: 150, x_from: '2026-11-22', x_to: '2026-11-25T18:00' };
  assert.deepEqual(changedChart(held, FIELDS, { colour: 'result' }), { ...held, colour: 'result' });
  assert.deepEqual(changedChart(held, FIELDS, { x: 'created' }), { kind: 'scatter', x: 'created', y: ['seconds'], y_from: 75, y_to: 150 }, 'an x range goes with its x axis');
  assert.deepEqual(changedChart(held, FIELDS, { y_from: null, y_to: null, x_from: null, x_to: null }), { kind: 'scatter', x: 'date', time: 'began', y: ['seconds'] });
  assert.deepEqual(changedChart({ ...held, y_from: 0 }, FIELDS, { log: true }), { kind: 'scatter', x: 'date', time: 'began', y: ['seconds'], log: true, x_from: '2026-11-22', x_to: '2026-11-25T18:00' }, 'a log scale holds nothing at nothing');
});

test('a held range is drawn by the times its rows are placed at, and a zoom kept as the view keeps one', () => {
  assert.deepEqual(heldFor(null), {});
  assert.deepEqual(heldFor({ y_from: 75 }), { y: { lo: 75, hi: null } });
  assert.deepEqual(heldFor({ x_from: '2026-11-22', x_to: '2026-11-25T18:00' }), { x: { lo: Date.UTC(2026, 10, 22), hi: Date.UTC(2026, 10, 25, 18) } });
  assert.deepEqual(keptRange({ y: { lo: 74.99999, hi: 150.0001 }, x: { lo: Date.UTC(2026, 10, 22, 9, 30), hi: Date.UTC(2026, 10, 23) } }, true), { y_from: 75, y_to: 150, x_from: '2026-11-22T09:30', x_to: '2026-11-23' });
  assert.deepEqual(keptRange({ x: { lo: 1.23456, hi: 9 } }, false), { x_from: 1.235, x_to: 9 });
});

test('bars counted by a choice are drawn in the order of their value where the view says so, and back by the axis', () => {
  const said = changedChart({ kind: 'bars', x: 'kind', count: true }, FIELDS, { order: 'value' });
  assert.equal(said.order, 'value');
  const columns = chartColumns(FIELDS, [...ROWS, row(5, { title: 'build docs', kind: 'build' })], said);
  assert.deepEqual(plotted(columns, choiceFor(said, columns)).labels, ['build', 'check', 'install']);
  const checks = chartColumns(FIELDS, [...ROWS, row(5, { title: 'check docs', kind: 'check' }), row(6, { title: 'check ui', kind: 'check' })], said);
  assert.deepEqual(plotted(checks, choiceFor(said, checks)).labels, ['check', 'build', 'install'], 'the most first');
  assert.deepEqual(plotted(checks, choiceFor({ kind: 'bars', x: 'kind', count: true }, checks)).labels, ['build', 'check', 'install'], 'as the choice declares them');
  assert.equal(changedChart(said, FIELDS, { order: 'axis' }).order, undefined, 'by the axis is saying none');
});
