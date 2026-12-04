import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Plotted } from './charts.ts';
import { apart, shownGuess, shownOffers } from './shownchart.ts';
import type { Field } from './table.ts';

const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });

test("a build's samples are first drawn as lines along their seconds, up every other number", () => {
  const samples = [field('title', 'text'), field('build', 'record', ['builds']), field('at', 'number'), field('cpu', 'number'), field('memory', 'number')];
  assert.deepEqual(shownGuess(samples, 'build'), { kind: 'lines', x: 'at', y: ['cpu', 'memory'] });
  const { along, up } = shownOffers(samples, 'build');
  assert.deepEqual(along.map((one) => one.name), ['title', 'at', 'cpu', 'memory'], 'never along the relation itself');
  assert.deepEqual(up.map((one) => one.name), ['at', 'cpu', 'memory']);
});

test('with one number, it is drawn along a day, or else along words; with none, there is nothing to guess', () => {
  assert.deepEqual(shownGuess([field('week', 'record', ['weeks']), field('day', 'date'), field('steps', 'number')], 'week'), { kind: 'lines', x: 'day', y: ['steps'] });
  assert.deepEqual(shownGuess([field('week', 'record', ['weeks']), field('title', 'text'), field('steps', 'number')], 'week'), { kind: 'lines', x: 'title', y: ['steps'] });
  assert.equal(shownGuess([field('week', 'record', ['weeks']), field('title', 'text')], 'week'), null);
  assert.equal(shownGuess([field('week', 'record', ['weeks']), field('steps', 'number')], 'week'), null, 'nothing to draw it along');
});

test('each column drawn is a panel of its own, a column coloured by another one panel with its parts', () => {
  const series = (name: string, of?: string) => ({ name, slot: 0, values: [], texts: [], ...(of ? { of } : {}) });
  const plot: Plotted = { axis: 'At', labels: [], xs: null, names: [], panels: [{ unit: '', series: [series('CPU'), series('Memory')] }] };
  assert.deepEqual(apart(plot).panels.map((panel) => panel.series.map((one) => one.name)), [['CPU'], ['Memory']]);
  const coloured: Plotted = { ...plot, panels: [{ unit: '', series: [series('CPU · ok', 'CPU'), series('CPU · slow', 'CPU'), series('Memory · ok', 'Memory')] }] };
  assert.deepEqual(apart(coloured).panels.map((panel) => panel.series.map((one) => one.name)), [['CPU · ok', 'CPU · slow'], ['Memory · ok']]);
});
