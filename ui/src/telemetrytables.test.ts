import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  columnOf,
  conditionOf,
  conditionSaid,
  boxesOf,
  keptOf,
  keepRefused,
  levelOfTable,
  madeContract,
  maskingOf,
  roomFor,
  roundsADay,
  servicesOf,
  signalOf,
  withColumn,
  withKeep,
  withLevel,
  withMasking,
  withoutColumn,
  partSaid,
  unfinished,
  withKept,
  withServices,
  WORDS,
} from './telemetrytables.ts';
import type { TelemetryContract } from './telemetrytables.ts';

const spans = (): TelemetryContract => ({
  name: 'Spans',
  fills: 'spans',
  source: { kind: 'event', topic: 'otel.spans.shop', items: 'items' },
  sync: { when: 'each', key: 'id', history: false },
  fields: [
    { from: 'name', to: 'name', kind: 'text' },
    { from: 'id', to: 'id', kind: 'text' },
    { from: 'start', to: 'start', kind: 'date', change: 'moment-from-ms' },
  ],
  keep: { days: 7, trash_days: 1 },
});

test('the signal a contract hears is read from its topic, and none where it is no telemetry', () => {
  assert.equal(signalOf(spans()), 'spans');
  assert.equal(signalOf({ source: { kind: 'event', topic: 'otel.logs.film-1' } }), 'logs');
  assert.equal(signalOf({ source: { kind: 'event', topic: 'build.ran' } }), null);
  assert.equal(signalOf({ source: { kind: 'event', topic: 'otel.traces.shop' } }), null);
  assert.equal(signalOf(null), null);
});

test('services, a level and other filters are each their own condition, and the rest stay as they were', () => {
  let contract = withServices(spans(), [' storefront ', 'payments', 'storefront', '']);
  assert.deepEqual(servicesOf(contract), ['storefront', 'payments']);
  contract = withKept(contract, 'all', [{ field: 'status', is: 'error' }]);
  contract = withLevel(contract, 'info');
  assert.equal(levelOfTable(contract), 'info');
  assert.deepEqual(keptOf(contract), { join: 'all', parts: [{ field: 'status', is: 'error' }] });
  // Every service again: the condition goes, the others stay.
  contract = withServices(contract, []);
  assert.deepEqual(servicesOf(contract), []);
  assert.deepEqual(contract.source.where, [{ field: 'status', is: 'error' }, { field: 'severity', at_least: 'info' }]);
  contract = withLevel(withKept(contract, 'all', []), null);
  assert.equal(contract.source.where, undefined, 'no where is written where nothing is kept only');
  assert.equal(spans().source.where, undefined, 'the contract it was made from is not changed');
});

test('rules joined by or are one group beside the services and the level, read back as the builder drew them', () => {
  const slow = { field: 'ms', at_least: 2000 };
  const failed = { field: 'status', is: 'error' };
  let contract = withServices(spans(), ['storefront']);
  contract = withLevel(contract, 'warn');
  contract = withKept(contract, 'any', [failed, slow]);
  assert.deepEqual(contract.source.where, [{ field: 'service', in: ['storefront'] }, { any: [failed, slow] }, { field: 'severity', at_least: 'warn' }]);
  assert.deepEqual(keptOf(contract), { join: 'any', parts: [failed, slow] });
  assert.equal(partSaid(contract.source.where![1]!), 'any of (status is error; ms is at least 2000)');
  // Groups in groups; and joined by and again, the lines stand side by side.
  contract = withKept(contract, 'any', [failed, { all: [slow, { field: 'route', starts: '/pay' }] }]);
  assert.equal(partSaid(contract.source.where![1]!), 'any of (status is error; all of (ms is at least 2000; route starts with /pay))');
  contract = withKept(contract, 'all', [failed, slow]);
  assert.deepEqual(contract.source.where, [{ field: 'service', in: ['storefront'] }, failed, slow, { field: 'severity', at_least: 'warn' }]);
  // A rule whose boxes are no condition yet is its field alone, and holds a save back; its boxes come back as typed.
  assert.ok(unfinished([failed, { any: [{ field: 'route' }] }]));
  assert.ok(!unfinished([failed, { any: [slow] }]));
  assert.deepEqual(boxesOf({ field: 'service', in: ['a', 'b'] }), { field: 'service', word: 'in', value: 'a, b' });
  assert.deepEqual(boxesOf({ field: 'route' }), { field: 'route', word: 'is', value: '' });
});

test('a filter is made of its three boxes, and refused in a sentence where it cannot be', () => {
  assert.deepEqual(conditionOf('status', 'is', ' error '), { field: 'status', is: 'error' });
  assert.deepEqual(conditionOf('service', 'in', 'a, b,,c'), { field: 'service', in: ['a', 'b', 'c'] });
  assert.deepEqual(conditionOf('route', 'starts', '/checkout'), { field: 'route', starts: '/checkout' });
  assert.deepEqual(conditionOf('service', 'not', 'health'), { field: 'service', not: 'health' });
  assert.ok('wrong' in conditionOf('', 'is', 'x'));
  assert.ok('wrong' in conditionOf('status', 'is', ' '));
  assert.ok('wrong' in conditionOf('service', 'in', ', ,'));
  assert.equal(conditionSaid({ field: 'service', in: ['a', 'b'] }), 'service is one of a, b');
  assert.equal(conditionSaid({ field: 'route', starts: '/checkout' }), 'route starts with /checkout');
  assert.equal(conditionSaid({ field: 'severity', at_least: 'warn' }), 'severity is at least warn');
  assert.equal(conditionSaid({ field: 'ms', at_most: 20 }), 'ms is at most 20');
  assert.equal(conditionSaid({ field: 'service', not: ['a', 'b'] }), 'service is not a, b');
});

test('at least and at most take a number, or a log level, and a number field is refused anything but a number', () => {
  assert.deepEqual(conditionOf('ms', 'at_least', ' 20 ', 'spans'), { field: 'ms', at_least: 20 });
  assert.deepEqual(conditionOf('ms', 'at_most', '12.5', 'spans'), { field: 'ms', at_most: 12.5 });
  assert.deepEqual(conditionOf('severity', 'at_most', 'WARN', 'logs'), { field: 'severity', at_most: 'warn' });
  assert.deepEqual(conditionOf('attributes.retries', 'at_least', '3', 'spans'), { field: 'attributes.retries', at_least: 3 });
  assert.deepEqual(conditionOf('ms', 'at_least', 'warn', 'spans'), { wrong: 'ms is a number: say one, as 20.' });
  assert.deepEqual(conditionOf('ms', 'at_most', 'slow', 'spans'), { wrong: 'ms is a number: say one, as 20.' });
  assert.deepEqual(conditionOf('severity', 'at_least', '3', 'logs'), { wrong: 'severity is a log level: trace, debug, info, warn, error or fatal.' });
  assert.deepEqual(conditionOf('route', 'at_least', 'long', 'spans'), { wrong: 'Say a number, or a log level: trace, debug, info, warn, error or fatal.' });
  assert.ok('wrong' in conditionOf('ms', 'at_least', ' ', 'spans'));
  // Both offered, after what was offered before.
  assert.deepEqual(
    WORDS.map((one) => one.says),
    ['is', 'is not', 'starts with', 'is one of', 'is at least', 'is at most'],
  );
});

test('a column of an attribute is named by its key, one of a name the table has is refused, and one taken away is not written', () => {
  assert.equal(columnOf('customer.tier'), 'customer_tier');
  assert.equal(columnOf('HTTP.Method'), 'http_method');
  assert.equal(columnOf('1st'), 'a_1st');
  const added = withColumn(spans(), 'attributes.customer.tier', 'tier');
  assert.ok(!('wrong' in added));
  assert.deepEqual((added as TelemetryContract).fields.at(-1), { from: 'attributes.customer.tier', to: 'tier', kind: 'text' });
  assert.deepEqual(withColumn(spans(), 'attributes.name', 'name'), { wrong: 'Spans has a column name already.' });
  assert.deepEqual(withoutColumn(spans(), 'start').fields.map((one) => one.to), ['name', 'id']);
});

test('a column is masked or hashed in this table, and a date is left as it is', () => {
  let contract = withMasking(spans(), 'name', 'hash');
  assert.equal(maskingOf(contract, 'name'), 'hash');
  contract = withMasking(contract, 'name', 'mask');
  assert.equal(maskingOf(contract, 'name'), 'mask');
  contract = withMasking(contract, 'name', '');
  assert.deepEqual(contract.fields[0], { from: 'name', to: 'name', kind: 'text' });
  assert.deepEqual(withMasking(spans(), 'start', 'hash').fields[2], spans().fields[2]);
});

test('how long rows are kept is a whole number of days, kept a day in the Trash after', () => {
  assert.deepEqual(withKeep(spans(), 30).keep, { days: 30, trash_days: 1 });
  assert.equal(keepRefused('30'), null);
  assert.ok(keepRefused('0'));
  assert.ok(keepRefused('1.5'));
  assert.ok(keepRefused('4000'));
});

test('New table from telemetry makes a contract of the signal, keyed by id, with what it keeps', () => {
  const made = madeContract(
    { name: ' Checkout errors ', signal: 'spans', project: 'shop', services: ['storefront'], kept: { join: 'all', parts: [{ field: 'status', is: 'error' }] }, columns: ['name', 'error'], days: 30 },
    'checkout-errors',
  );
  assert.equal(made.name, 'Checkout errors');
  assert.equal(made.source.topic, 'otel.spans.shop');
  assert.equal(made.sync.key, 'id');
  assert.deepEqual(made.fields.map((one) => one.to), ['name', 'id', 'error']);
  assert.deepEqual(made.source.where, [{ field: 'service', in: ['storefront'] }, { field: 'status', is: 'error' }]);
  assert.deepEqual(made.keep, { days: 30, trash_days: 1 });
  // Every field where none is chosen; a logs table at a level of its own.
  const logs = madeContract({ name: 'Info', signal: 'logs', project: 'shop', services: [], kept: { join: 'all', parts: [] }, columns: [], days: 7, level: 'info' }, 'info');
  assert.equal(logs.fields.length, 8);
  assert.deepEqual(logs.source.where, [{ field: 'severity', at_least: 'info' }]);
  assert.equal(logs.fields.find((one) => one.to === 'time')?.change, 'moment-from-ms');
});

test('what a table costs and whether another may be made are counted per signal', () => {
  assert.equal(roundsADay(60), 86_400);
  assert.deepEqual(roomFor([{ signal: 'spans' }, { signal: 'logs' }, { signal: 'spans' }], 'spans', 2), { count: 2, room: false });
  assert.deepEqual(roomFor([{ signal: 'spans' }], 'logs', 5), { count: 0, room: true });
});
