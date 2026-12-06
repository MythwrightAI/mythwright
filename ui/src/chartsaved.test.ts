import assert from 'node:assert/strict';
import { test } from 'node:test';
import { csvCell, csvOf, fileNamed, pointsCsv } from './chartsaved.ts';

test('a cell of CSV is quoted only where it holds a comma, a quote, a line’s end or a space at an end', () => {
  assert.equal(csvCell('900'), '900');
  assert.equal(csvCell('1,234'), '"1,234"');
  assert.equal(csvCell('say "hi"'), '"say ""hi"""');
  assert.equal(csvCell('two\nlines'), '"two\nlines"');
  assert.equal(csvCell(' padded'), '" padded"');
  assert.equal(csvOf([['a', 'b'], ['1', '2']]), 'a,b\r\n1,2\r\n');
});

test('the points in range are a line a place in order along the x axis, each series its value there or nothing', () => {
  const plot = { axis: 'Day', labels: ['Mon', 'Tue', 'Wed', 'Thu'], names: ['Mon', 'Tue', 'Wed', 'Thu'], rows: null, xs: null };
  const series = [
    { name: 'Builds', texts: ['3', '1,200', '5', '7'] },
    { name: 'Failed', texts: ['0', '1', '2', '0'] },
  ];
  const places = new Map([
    ['Builds', [1, 2]],
    ['Failed', [2, 3]],
  ]);
  assert.equal(pointsCsv(plot, series, places), 'Day,Builds,Failed\r\nTue,"1,200",\r\nWed,5,2\r\nThu,,0\r\n');
  assert.equal(pointsCsv(plot, series, new Map()), 'Day,Builds,Failed\r\n', 'nothing in range is the heads alone');
});

test('points placed along numbers are in the order of their numbers, named by their rows, a coloured series by its column and value', () => {
  const plot = { axis: 'Date', labels: ['Nov 23', 'Nov 22'], names: ['check 2', 'build 1'], rows: [1, 0], xs: [200, 100] };
  const series = [
    { name: 'passed', of: 'Seconds', texts: ['', '40'] },
    { name: 'failed', of: 'Seconds', texts: ['900', ''] },
  ];
  const places = new Map([
    ['passed', [1]],
    ['failed', [0]],
  ]);
  assert.equal(pointsCsv(plot, series, places), 'Name,Date,Seconds (passed),Seconds (failed)\r\nbuild 1,Nov 22,40,\r\ncheck 2,Nov 23,,900\r\n');
});

test('a file of a chart is named by its words, with nothing a file’s name may not hold', () => {
  assert.equal(fileNamed('Seconds (s)', 'png'), 'Seconds (s).png');
  assert.equal(fileNamed('p99 / Throughput: ms', 'svg'), 'p99 Throughput ms.svg');
  assert.equal(fileNamed('  ', 'csv'), 'Chart.csv');
});
