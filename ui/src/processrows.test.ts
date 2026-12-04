import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Instance } from './api.ts';
import { filtered } from './filtering.ts';
import { drawnFields, FIRST_VIEWS, labelsAmong, labelsOf, labelWord, PIPELINES_VIEW, PROCESSES_LIST, processFields, processRows, relabelled, underRow } from './processrows.ts';
import { rowGraph } from './rowgraph.ts';
import { depthsOf } from './rowtree.ts';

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

const calling = { project: (id: string) => (id === 'shop' ? 'Shop' : id), conductor: (actor: string) => (actor === 'conductor:@' ? 'conductor' : `${actor.slice('conductor:'.length)} conductor`) };

const factory = process('in_f', { blueprint: 'std/conductor@2', key: 'conductor', project: null, labels: ['conductor'] });
const shop = process('in_cs', { blueprint: 'std/conductor@2', key: 'conductor', supervisor: 'in_f', labels: ['conductor'] });
const fill = process('in_fill', { key: 'build-times', supervisor: 'in_cs', labels: ['pipeline'], holds: ['table:builds'] });
const child = process('in_child', { blueprint: 'std/run', key: 'round-1', parent: 'in_fill', status: 'failed', error: 'step `go` failed' });
const warned = process('in_w', { blueprint: 'mine', supervisor: 'in_cs', status: 'stopped', error: 'went on as it was' });
const all = [child, fill, warned, shop, factory];

test('a process is a row in the tree’s order, saying what it runs, how it stands, its labels and what looks after it', () => {
  const { rows } = processRows(all, calling);
  assert.deepEqual(rows.map((row) => row.id), ['in_f', 'in_cs', 'in_fill', 'in_child', 'in_w']);
  assert.deepEqual(rows.map((row) => row.number), [1, 2, 3, 4, 5]);
  const of = (id: string) => rows.find((row) => row.id === id)!.data;
  assert.deepEqual(of('in_fill'), { title: 'std/fill', status: 'active', decided: null, note: null, labels: ['pipeline'], key: 'build-times', project: 'Shop', environment: null, looked: 'shop conductor', under: 'in_cs', holds: 'table:builds', updated: 7 });
  assert.equal(of('in_cs').looked, 'conductor');
  assert.equal(of('in_f').under, null);
  assert.equal(of('in_child').under, 'in_fill');
  assert.equal(of('in_child').note, 'step go failed');
  assert.equal(of('in_child').decided, null, 'a child is looked after by what started it');
  assert.equal(of('in_f').project, null);
});

test('what looks after a process that is not listed is said as its place’s conductor', () => {
  const { rows } = processRows([fill], calling);
  assert.equal(rows[0]!.data.looked, 'shop conductor');
  const conductor = processRows([process('in_cs', { blueprint: 'std/conductor', supervisor: 'in_f' })], calling).rows[0]!.data;
  assert.equal(conductor.looked, 'conductor', 'a conductor is looked after by the factory’s');
});

test('where its project has environments, a process under none says so', () => {
  const { rows } = processRows([fill, process('in_e', { environment: 'dev' })], { ...calling, hasEnvironments: () => true });
  assert.deepEqual(rows.map((row) => row.data.environment), ['none', 'dev']);
});

test('the rows name each other as what they are under, which the graph draws as lines', () => {
  const { rows, named } = processRows(all, calling);
  assert.equal(named[PROCESSES_LIST]!.rows.find((row) => row.id === 'in_fill')!.data.title, 'std/fill (build-times)');
  const graph = rowGraph({ table: PROCESSES_LIST, rows, fields: processFields(), named });
  assert.equal(graph.read.edges.length, 4);
  assert.equal(underRow(rows[0]!), null);
  assert.equal(underRow(rows[2]!), 'in_cs');
});

test('the rows set in as deep as the tree has them', () => {
  const { rows } = processRows(all, calling);
  assert.deepEqual([...depthsOf(rows, rows, underRow)], [['in_cs', 1], ['in_fill', 2], ['in_child', 3], ['in_w', 2]]);
});

test('the Pipelines view holds the list to the processes labelled pipeline', () => {
  const { rows } = processRows(all, calling);
  const view = FIRST_VIEWS.find((one) => one.name === PIPELINES_VIEW)!;
  assert.deepEqual(filtered(rows, view.filter ?? [], processFields(labelsAmong(all)), { now: Date.now(), zone: 'UTC', me: null }).map((row) => row.id), ['in_fill']);
});

test('labels are a process’s list of words, and a mapping from a daemon before is none', () => {
  assert.deepEqual(labelsOf({ labels: ['pipeline', 3, 'x'] }), ['pipeline', 'x']);
  assert.deepEqual(labelsOf({ labels: { experiment: 'a' } }), []);
  assert.deepEqual(labelsOf({}), []);
  assert.deepEqual(labelsAmong([{ labels: ['nightly'] }, { labels: ['pipeline'] }]), ['pipeline', 'conductor', 'nightly']);
  assert.deepEqual(processFields(['pipeline', 'nightly']).find((field) => field.name === 'labels')!.of, ['pipeline', 'nightly']);
});

test('a change of labels is sent as what is added and what is removed, each once', () => {
  assert.deepEqual(relabelled(['pipeline'], ['pipeline', 'nightly', 'nightly']), { add: ['nightly'], remove: [] });
  assert.deepEqual(relabelled(['pipeline', 'nightly'], ['nightly']), { add: [], remove: ['pipeline'] });
  assert.deepEqual(relabelled(['a'], ['a']), { add: [], remove: [] });
  assert.equal(labelWord('  Nightly build! '), 'nightly-build');
  assert.equal(labelWord('a_b'), 'a-b');
  assert.equal(labelWord(' !! '), null);
});

test('what no row says anything in, a note or what was decided, is no column until one does; and a column may be left out', () => {
  const names = (rows: Instance[], leave: string[] = []) => drawnFields(processFields(), processRows(rows, calling).rows, leave).map((one) => one.name);
  assert.deepEqual(names([fill]), ['title', 'status', 'labels', 'key', 'project', 'environment', 'looked', 'under', 'holds', 'updated', 'details']);
  assert.ok(names([fill, child]).includes('note'));
  assert.ok(!names([fill, child]).includes('decided'), 'a child that failed is no decision of a conductor');
  assert.ok(names([process('in_x', { status: 'failed', decided: 'told', supervisor: 'in_cs' })]).includes('decided'));
  assert.ok(!names([fill], ['project']).includes('project'));
});
