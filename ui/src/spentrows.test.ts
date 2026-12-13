import assert from 'node:assert/strict';
import { test } from 'node:test';
import { spentFields, spentHead, spentOver, spentRows } from './spentrows.ts';
import type { Spent, SpentTable } from './spentrows.ts';
import { sorted } from './table.ts';

const row = (more: Partial<Spent>): Spent => ({
  part: 'daemon',
  part_said: 'Daemon',
  what: 'Async workers',
  project: null,
  state: 'rest',
  processes: 0,
  threads: 9,
  cpu_ms: 3,
  wakes: 41,
  memory_mb: null,
  peak_mb: null,
  disk_mb: null,
  read_mb: null,
  written_mb: 0,
  said: "its memory is the daemon's, said of it as a whole",
  ...more,
});

const rows: Spent[] = [
  row({}),
  row({ part: 'project', part_said: 'Project', what: 'Database', project: 'shop', threads: 1, cpu_ms: 120, state: 'flight', disk_mb: 3.5 }),
  row({ part: 'turn', part_said: 'Agent turn', what: 'builder-shop', project: 'shop', processes: 3, threads: 30, cpu_ms: 9000, memory_mb: 410.5, state: 'flight', said: null }),
];

test('what spends is a row with its part and state said in words, and its figures as numbers', () => {
  const fields = spentFields();
  assert.deepEqual(
    fields.filter((one) => !one.hidden).map((one) => [one.name, one.kind]),
    [
      ['what', 'text'],
      ['part', 'choice'],
      ['project', 'text'],
      ['state', 'choice'],
      ['cpu', 'number'],
      ['memory', 'number'],
      ['disk', 'number'],
      ['written', 'number'],
      ['wakes', 'number'],
      ['processes', 'number'],
      ['said', 'text'],
    ],
  );
  const made = spentRows(rows);
  assert.deepEqual(made.map((one) => one.id), ['daemon::Async workers', 'project:shop:Database', 'turn:shop:builder-shop']);
  assert.deepEqual(made[2]!.data, {
    what: 'builder-shop',
    part: 'Agent turn',
    project: 'shop',
    state: 'In flight',
    cpu: 9000,
    memory: 410.5,
    peak: null,
    disk: null,
    written: 0,
    read: null,
    wakes: 41,
    processes: 3,
    threads: 30,
    said: null,
  });
  // Every part and state a row says is one its column offers.
  const of = (name: string) => fields.find((one) => one.name === name)!.of;
  assert.ok(made.every((one) => of('part').includes(String(one.data.part)) && of('state').includes(String(one.data.state))));
});

test('the rows sort by what they spend as numbers, the most first', () => {
  const made = spentRows(rows);
  const order = sorted(made, spentFields(), [{ field: 'cpu', down: true }]).map((one) => one.data.what);
  assert.deepEqual(order, ['builder-shop', 'Database', 'Async workers']);
});

test('the factorys page says the machine and the daemon over the table, and over how long it was spent', () => {
  const table: SpentTable = {
    given: true,
    at: 0,
    over_ms: 5000,
    every_ms: 5000,
    machine: { cpus: 32, load1: 1.5, total_mem_mb: 40960, free_mem_mb: 20480, free_disk_mb: 140000, os: 'Linux' },
    daemon: { memory_mb: 230, peak_mb: 260, threads: 40, cpu_ms: 12, wakes: 50 },
    rows,
  };
  assert.deepEqual(spentHead(table), [
    'This machine: 32 processors, load 1.50, 20.0 GB of 40.0 GB memory free, 136.7 GB free on its disk.',
    'The daemon: 230 MB held (at most 260 MB), 40 threads, 12 ms of a processor a minute.',
  ]);
  assert.equal(spentOver(table), "a minute's worth over the last 5 s, sampled every 5 s while this page is open");
  assert.equal(spentOver({ ...table, over_ms: null }), "a minute's worth since each began, sampled every 5 s while this page is open");
  // A workspace's or a project's page is handed neither.
  assert.deepEqual(spentHead({ given: true, rows }), []);
  assert.equal(spentOver({ given: false, said: 'no figures', rows: [] }), '');
});
