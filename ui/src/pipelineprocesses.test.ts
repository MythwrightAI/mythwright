import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Instance } from './api.ts';
import { filtered } from './filtering.ts';
import { heldToPipelines, noPipelines, pipelinesAmong, PAGE_VIEWS, pageFields, pageRows, processOf, withPipelines } from './pipelineprocesses.ts';
import { PIPELINES_LIST, SOURCES, TABLES } from './pipelinerows.ts';
import { ALL_PROCESSES, PIPELINES_VIEW, processRows } from './processrows.ts';
import { rowGraph } from './rowgraph.ts';
import type { Named, Row } from './table.ts';

const process = (id: string, more: Partial<Instance> = {}): Instance => ({
  id,
  blueprint: 'std/fill@3',
  revision: 'r',
  params: {},
  state: {},
  status: 'active',
  parent: null,
  key: id,
  target: null,
  project: 'shop',
  labels: [],
  holds: [],
  error: null,
  created: 1,
  updated: 7,
  ...more,
});

const calling = { project: (id: string) => (id === 'shop' ? 'Shop' : id), conductor: (actor: string) => `${actor.slice('conductor:'.length)} conductor` };

const conductor = process('in_cs', { blueprint: 'std/conductor@2', key: 'conductor', supervisor: 'in_f', labels: ['conductor'] });
const fill = process('in_fill', { key: 'fill-shop-fills-1', supervisor: 'in_cs', labels: ['pipeline'] });
const round = process('in_round', { blueprint: 'std/run', key: 'round-1', parent: 'in_fill' });
const nightly = process('in_n1', { blueprint: 'nightly@2', key: 'nightly', supervisor: 'in_cs', updated: 3 });
const later = process('in_n2', { blueprint: 'nightly@2', key: 'nightly-2', supervisor: 'in_cs', updated: 9 });
const deploy = process('in_d', { blueprint: 'deploy', key: 'deploy', supervisor: 'in_cs', status: 'failed' });
const all = [conductor, fill, round, nightly, later, deploy];

const row = (id: string, data: Record<string, unknown>): Row => ({ id, number: 0, position: 0, created: 0, updated: 0, data });
const thing = (id: string, title: string): Row => row(id, { title });
const title = [{ name: 'title', kind: 'text', of: [], required: true }];
const pipelines = {
  rows: [
    row('fill:Build times', { title: 'Build times', does: 'build.ran → Builds', source: ['event:build.ran'], fills: 'builds', state: 'On' }),
    row('runs:nightly', { title: 'nightly', does: 'by hand → nightly', source: ['starts:by hand'], fills: null, state: null }),
    row('runs:weekly', { title: 'weekly', does: 'by hand → weekly', source: ['starts:by hand'], fills: null, state: 'Paused' }),
  ],
  named: { [SOURCES]: { fields: title, rows: [thing('event:build.ran', 'build.ran'), thing('starts:by hand', 'By hand')] }, [TABLES]: { fields: title, rows: [thing('builds', 'Builds')] } } as Named,
};
const reader = { now: Date.now(), zone: 'UTC', me: null };
const by = { fills: { 'fill:Build times': 'in_fill' } };

test('the process that runs a pipeline is a fill’s own, a file being connected’s, and the latest root of its blueprint', () => {
  assert.equal(processOf(pipelines.rows[0]!, all, by)?.id, 'in_fill');
  assert.equal(processOf(pipelines.rows[1]!, all, by)?.id, 'in_n2');
  assert.equal(processOf(pipelines.rows[2]!, all, by), null);
  assert.equal(processOf(row('connect:in_fill', {}), all, by)?.id, 'in_fill');
  assert.equal(processOf(row('fill:Gone', {}), all, { fills: { 'fill:Gone': null } }), null);
});

test('a pipeline is said on the row of its process, one nothing has run is a row of its own, and each opens its pipeline', () => {
  const page = pageRows(processRows(all, calling), pipelines, all, by);
  // Known by its pipeline's id where it runs one, as it was before it ran; what it started is under that.
  assert.deepEqual(page.rows.map((one) => one.id), ['in_cs', 'fill:Build times', 'in_round', 'in_n1', 'runs:nightly', 'in_d', 'runs:weekly']);
  assert.deepEqual(page.rows.map((one) => one.data.under), [null, 'in_cs', 'fill:Build times', 'in_cs', 'in_cs', 'in_cs', null]);
  const built = page.rows[1]!;
  // Called by what it does for the project, with how it stands as its process.
  assert.deepEqual([built.data.title, built.data.status, built.data.state, built.data.fills, built.data.labels], ['Build times', 'active', 'On', 'builds', ['pipeline']]);
  // One that runs is labelled a pipeline where it is said, though its blueprint says no label.
  assert.deepEqual([page.rows[4]!.data.title, page.rows[4]!.data.does, page.rows[4]!.data.blueprint, page.rows[4]!.data.labels], ['nightly', 'by hand → nightly', 'nightly', ['pipeline']]);
  assert.deepEqual(page.rows[3]!.data.labels, []);
  const weekly = page.rows[6]!;
  assert.deepEqual([weekly.number, weekly.data.status, weekly.data.under, weekly.data.labels], [7, null, null, ['pipeline']]);
  assert.deepEqual(page.pipelines, { 'fill:Build times': 'fill:Build times', 'runs:nightly': 'runs:nightly', 'runs:weekly': 'runs:weekly' });
  assert.equal(page.processes['fill:Build times'], 'in_fill');
  assert.equal(page.processes['runs:weekly'], undefined);
  // What a row is under is among the page's own rows, called as the page calls them.
  assert.deepEqual(Object.keys(page.named).sort(), ['@sources', '@tables', PIPELINES_LIST].sort());
  assert.equal(page.named[PIPELINES_LIST]!.rows.find((one) => one.id === 'fill:Build times')!.data.title, 'Build times');
});

test('its views are Pipelines, held to the label, and All processes, each without the other’s columns', () => {
  const page = pageRows(processRows(all, calling), pipelines, all, by);
  const [first, second] = PAGE_VIEWS;
  assert.deepEqual([first!.name, second!.name], [PIPELINES_VIEW, ALL_PROCESSES]);
  const fields = pageFields();
  // Its name, what it does and the blueprint that does it first, as Activity's Processes says them.
  assert.deepEqual(fields.slice(0, 4).map((one) => one.label_chosen ?? one.name), ['Name', 'Does', 'Blueprint', 'status']);
  assert.equal(fields.filter((one) => one.name === 'does').length, 1);
  assert.ok(!fields.some((one) => one.name === 'project'));
  assert.deepEqual(fields.find((one) => one.name === 'under')!.of, [PIPELINES_LIST]);
  const shown = filtered(page.rows, first!.filter ?? [], fields, reader);
  assert.deepEqual(shown.map((one) => one.id), ['fill:Build times', 'runs:nightly', 'runs:weekly']);
  assert.ok(first!.hides!.includes('key') && !first!.hides!.includes('state'));
  assert.ok(second!.hides!.includes('state') && !second!.hides!.includes('key'));
});

test('a graph of its pipelines draws their sources and tables, and no process that is none of them', () => {
  const page = pageRows(processRows(all, calling), pipelines, all, by);
  const fields = pageFields();
  const shown = filtered(page.rows, PAGE_VIEWS[0]!.filter ?? [], fields, reader);
  const { [PIPELINES_LIST]: _, ...others } = page.named;
  const { read } = rowGraph({ table: PIPELINES_LIST, rows: shown, fields, named: others });
  assert.ok(!read.nodes.some((one) => one.id === 'in_cs' || one.title === 'shop conductor'), JSON.stringify(read.nodes));
  assert.equal(read.nodes.length, 6);
});

test('it says it has no pipelines where the view is held to them and none is, its conductor counting for none', () => {
  const page = pageRows(processRows([conductor, deploy], calling), { rows: [], named: {} }, [conductor, deploy], { fills: {} });
  assert.equal(noPipelines(PAGE_VIEWS[0]!, page.rows), true);
  assert.equal(noPipelines(PAGE_VIEWS[1]!, page.rows), false);
  assert.deepEqual(PAGE_VIEWS.map(heldToPipelines), [true, false]);
  const one = pageRows(processRows(all, calling), pipelines, all, by);
  assert.equal(noPipelines(PAGE_VIEWS[0]!, one.rows), false);
  // A view held to them is handed them alone, so that it counts pipelines and not some of every process.
  assert.deepEqual(pipelinesAmong(one.rows).map((row) => row.id), ['fill:Build times', 'runs:nightly', 'runs:weekly']);
});

test('Activity says the process that runs a pipeline as the page does: by its name, what it does, labelled a pipeline, by its own id', () => {
  const rows = withPipelines(processRows(all, calling).rows, all, { shop: { rows: pipelines.rows, by } });
  const of = (id: string) => rows.find((one) => one.id === id)!.data;
  assert.deepEqual([of('in_fill').title, of('in_fill').does, of('in_fill').blueprint, of('in_fill').labels], ['Build times', 'build.ran → Builds', 'std/fill', ['pipeline']]);
  assert.deepEqual([of('in_n2').title, of('in_n2').does, of('in_n2').labels], ['nightly', 'by hand → nightly', ['pipeline']]);
  // An earlier run of it, and what is no pipeline's, as they are.
  assert.deepEqual([of('in_n1').does, of('in_n1').labels, of('in_d').does], [null, [], null]);
  assert.deepEqual(rows.map((one) => one.id), processRows(all, calling).rows.map((one) => one.id));
  // Another project's pipelines say nothing of this one's processes.
  const elsewhere = withPipelines(processRows(all, calling).rows, all, { other: { rows: pipelines.rows, by } });
  assert.equal(elsewhere.find((one) => one.id === 'in_fill')!.data.does, null);
});
