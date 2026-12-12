import assert from 'node:assert/strict';
import { test } from 'node:test';
import { facing, GEAR } from './buttons.ts';
import type { Fill } from './fills.ts';
import { CONNECTING, ON, ONCE, PAUSED, PIPELINE_FIELDS, WAITS, actionOf, SOURCES, SYNCING, TABLES, fillSource, pausedOf, pipelineRows, rowIdOf, runningOf } from './pipelinerows.ts';
import { rowGraph } from './rowgraph.ts';

function builds(more: Partial<Fill> = {}): Fill {
  return {
    id: 'shop-fills-1',
    name: 'Build times',
    on: true,
    runs: true,
    instance: 'in_1',
    says: '',
    version: 2,
    contract: { name: 'Build times', fills: 'build-times', source: { kind: 'event', topic: 'build.ran' }, sync: { when: 'each' }, fields: [] },
    steps: {
      source: { last: 1000, today: 3, from: { who: 'Ada (with the key ci)', from: 'gate.sh', device: 'box' } },
      reads: { today: 3, refused: 1, none: 0 },
      shapes: { version: 2 },
      writes: { added: 2, changed: 1, removed: 0 },
    },
    failed: { writes: { count: 1, why: 'no room', run: 'r9' } },
    rounds: [],
    ...more,
  };
}

const called = (table: string) => (table === 'build-times' ? 'Build times' : table);

test('a pipeline that fills is a row with its source said by who said it, the table it fills, and what today came to', () => {
  const { rows, named } = pipelineRows([builds()], [], {}, called);
  assert.equal(rows.length, 1);
  const row = rows[0]!;
  assert.equal(row.id, rowIdOf('fill', 'Build times'));
  const source = 'event:build.ran|the key ci, from gate.sh on box';
  assert.deepEqual(row.data, { title: 'Build times', does: 'build.ran → Build times', source: [source], fills: 'build-times', state: ON, last: 1000, today: 3, refused: 1, failed: 1, contract: 2, syncs: null, next: null });
  assert.deepEqual(
    named[SOURCES]!.rows.map((one) => [one.id, one.data.title]),
    [[source, 'build.ran, said by the key ci, from gate.sh on box']],
  );
  assert.deepEqual(
    named[TABLES]!.rows.map((one) => [one.id, one.data.title]),
    [['build-times', 'Build times']],
  );
});

test('a paused pipeline that fills says Paused, and one never heard is its event alone', () => {
  const quiet = builds({ on: false, steps: { ...builds().steps, source: { last: null, today: 0, from: null } } });
  assert.deepEqual(fillSource(quiet), { id: 'event:build.ran', title: 'build.ran' });
  assert.equal(pipelineRows([quiet], [], {}, called).rows[0]!.data.state, PAUSED);
});

test('a pipeline that runs is a row with what starts it, and what its runs came to today', () => {
  const running = runningOf(['pipelines/check', 'deploy'], { 'pipelines/check': 'by hand; every 1h' }, { 'pipelines/check': false, deploy: null });
  const { rows, named } = pipelineRows([], running, { 'pipelines/check': { last: 50, today: 4, failed: 1, latest: [] } }, called);
  assert.deepEqual(
    rows.map((one) => [one.id, one.data.title, one.data.does, one.data.source, one.data.state, one.data.last, one.data.today, one.data.failed]),
    [
      [rowIdOf('runs', 'pipelines/check'), 'check', 'by hand; every 1h → check', ['starts:by hand', 'starts:every 1h'], ON, 50, 4, 1],
      [rowIdOf('runs', 'deploy'), 'deploy', 'by hand → deploy', ['starts:by hand'], null, null, 0, 0],
    ],
  );
  assert.deepEqual(
    named[SOURCES]!.rows.map((one) => one.data.title),
    ['By hand', 'Every 1h'],
  );
});

test('a pipeline is paused where every row of its triggers that names it is', () => {
  const rows = [{ data: { pipeline: 'a', paused: true } }, { data: { pipeline: 'b', paused: true } }, { data: { pipeline: 'b' } }];
  assert.equal(pausedOf(rows, 'a'), true);
  assert.equal(pausedOf(rows, 'b'), false);
  assert.equal(pausedOf(rows, 'c'), null);
});

test('laid out as a graph, a source feeds its pipelines and each pipeline its table, each source and table drawn once', () => {
  const other = builds({ name: 'Build counts', id: 'shop-fills-2' });
  const { rows, named } = pipelineRows([builds(), other], runningOf(['deploy'], {}, {}), {}, called);
  const graph = rowGraph({ table: 'pipelines', rows, fields: PIPELINE_FIELDS, named, called: (of) => of });
  assert.deepEqual(
    graph.read.nodes.map((one) => one.title),
    ['Build times', 'Build counts', 'deploy', 'build.ran, said by the key ci, from gate.sh on box', 'Build times', 'By hand'],
  );
  assert.equal(graph.read.edges.length, 5);
  assert.deepEqual(
    graph.legend.map((one) => [one.words, one.count]),
    [
      ['Rows', 3],
      [SOURCES, 2],
      [TABLES, 1],
    ],
  );
});

test('a table filled once from a file is a row that does its file into its table: its file and format, Once, and the rows its file was read as', () => {
  const connected = builds({
    origin: 'connect',
    contract: { name: 'Orders', fills: 'orders', source: { kind: 'file', path: 'data/orders.csv', format: 'csv' }, sync: { when: 'once' }, fields: [] },
    rounds: [{ run: 'r1', at: 5, status: 'ok', added: 40, changed: 0, removed: 0, refused: 0, rows: 42 }],
  });
  const { rows, named } = pipelineRows([connected], [], {}, called);
  assert.deepEqual([rows[0]!.data.does, rows[0]!.data.state, rows[0]!.data.today, rows[0]!.data.source], ['data/orders.csv → orders', ONCE, 42, ['file:data/orders.csv']]);
  assert.equal(named[SOURCES]!.rows[0]!.data.title, 'data/orders.csv (csv)');
});

test('a file being connected is a row until it is a pipeline that filled its table, Waits for you while its proposal waits', () => {
  const asked = (stage: string, more = {}) => ({ instance: `in_${stage}`, path: 'imports/customers.csv', stage, waits: stage === 'waiting', asked: 7, pipeline: 'Clients', table: 'clients', ...more });
  const { rows, named } = pipelineRows([], [], {}, called, [asked('waiting'), asked('reading', { pipeline: null, table: null }), asked('loaded'), asked('declined')]);
  assert.deepEqual(
    rows.map((one) => [one.id, one.data.title, one.data.does, one.data.state, one.data.fills, one.data.source]),
    [
      [rowIdOf('connect', 'in_waiting'), 'Clients', 'imports/customers.csv → clients', WAITS, 'clients', ['file:imports/customers.csv']],
      [rowIdOf('connect', 'in_reading'), 'customers.csv', 'imports/customers.csv → …', CONNECTING, null, ['file:imports/customers.csv']],
    ],
  );
  assert.deepEqual(
    named[SOURCES]!.rows.map((one) => one.data.title),
    ['imports/customers.csv'],
  );
  // Once the pipeline it made is listed, the pipeline is its row.
  const made = builds({ name: 'Clients', origin: 'connect' });
  assert.deepEqual(
    pipelineRows([made], [], {}, called, [asked('loading')]).rows.map((one) => one.id),
    [rowIdOf('fill', 'Clients')],
  );
});

test('a file kept in sync is its file into its table, and says where a round of it waits for you or is under way', () => {
  const kept = builds({ name: 'Clients', origin: 'connect', contract: { name: 'Clients', fills: 'clients', source: { kind: 'file', path: 'data/c.csv', format: 'csv' }, sync: { when: 'asked', key: 'email' }, fields: [] } });
  const round = (stage: string, waits: boolean) => ({ instance: 'in_r', path: 'data/c.csv', stage, waits, asked: 1, pipeline: 'Clients', table: 'clients', round: true });
  const drawn = (connects: Parameters<typeof pipelineRows>[4]) => pipelineRows([kept], [], {}, called, connects).rows;
  const [row] = drawn([]);
  assert.deepEqual([row!.data.does, row!.data.state, row!.data.source], ['data/c.csv → clients', ON, ['file:data/c.csv']]);
  assert.equal(drawn([round('waiting', true)])[0]!.data.state, WAITS);
  assert.equal(drawn([round('syncing', false)])[0]!.data.state, SYNCING);
  // A round that ended is the pipeline's state again; and a round is never a row of its own.
  assert.deepEqual(drawn([round('synced', false)]).map((one) => one.data.state), [ON]);
  // Sync now is the first of the Actions column's three icon buttons, Pause or resume the second, the gear of its
  // details the third (card 1100).
  const actions = PIPELINE_FIELDS.find((one) => one.name === 'actions' && one.kind === 'button');
  assert.deepEqual(Array.isArray(actions?.button) ? actions.button.map((one) => [one.label, one.shows]) : null, [['Sync now', 'icon'], ['Pause', 'icon'], ['Details', 'icon']]);
  // Pause reads Resume, with a play icon, on a pipeline whose State says it is paused.
  const pause = (Array.isArray(actions?.button) ? actions.button : [])[1]!;
  assert.deepEqual([facing(pause, { state: PAUSED }).label, facing(pause, { state: PAUSED }).icon], ['Resume', 'circle-play']);
  assert.deepEqual([facing(pause, { state: ON }).label, facing(pause, { state: ON }).icon], ['Pause', 'circle-pause']);
  assert.deepEqual([actionOf(1), actionOf(2), actionOf(3)], ['sync', 'switch', 'details']);
  assert.equal((Array.isArray(actions?.button) ? actions.button : [])[2]!.icon, GEAR, 'the client’s own gear');
});

test('a file kept in sync says when it syncs and, where it syncs by itself on a timer, when next', () => {
  const kept = (when: string, more: Partial<Fill> = {}) =>
    builds({ name: 'Clients', origin: 'connect', contract: { name: 'Clients', fills: 'clients', source: { kind: 'file', path: 'data/c.csv' }, sync: { when, key: 'email' }, fields: [] }, ...more });
  const drawn = (fill: Fill) => pipelineRows([fill], [], {}, called, [], 'Europe/Zagreb').rows[0]!.data;
  assert.deepEqual([drawn(kept('every 1h', { next: 5000 })).syncs, drawn(kept('every 1h', { next: 5000 })).next], ['Every hour', 5000]);
  assert.deepEqual([drawn(kept('at 02:00 UTC', { next: 7000 })).syncs, drawn(kept('at 02:00 UTC', { next: 7000 })).next], ['At 02:00 (UTC)', 7000]);
  assert.deepEqual([drawn(kept('watch')).syncs, drawn(kept('watch')).next], ['When the file changes', null]);
  assert.equal(drawn(kept('asked')).syncs, 'When you press Sync now');
  // Paused, nothing begins next; and a pipeline of events says nothing of either.
  assert.equal(drawn(kept('every 1h', { next: 5000, on: false })).next, null);
  assert.deepEqual([drawn(builds()).syncs, drawn(builds()).next], [null, null]);
  assert.ok(PIPELINE_FIELDS.some((one) => one.name === 'syncs') && PIPELINE_FIELDS.some((one) => one.name === 'next' && one.kind === 'time'));
});

test('a table kept to its last days is a row set off by its timer, keeping its table, with when it keeps it and next', () => {
  const retain = { table: 'build-times', days: 30, when: 'every 6h', deletes: 'trash' };
  const samples = builds({ name: 'Samples', origin: 'retain', next: 5000, contract: { name: 'Samples', fills: 'build-times', source: { kind: '' }, sync: { when: 'each' }, fields: [], retain } });
  const { rows, named } = pipelineRows([samples], [], {}, called);
  const row = rows[0]!.data;
  assert.equal(row.does, 'Every 6 hours → Build times');
  assert.deepEqual([row.source, row.fills, row.syncs, row.next], [['timer:every 6h'], 'build-times', 'Every 6 hours', 5000]);
  assert.equal(named[SOURCES]!.rows[0]!.data.title, 'Every 6 hours');
  assert.deepEqual(fillSource(samples), { id: 'timer:every 6h', title: 'Every 6 hours' });
});
