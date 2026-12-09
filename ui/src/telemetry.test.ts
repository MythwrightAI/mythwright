import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addresses, breakParts, captureRefused, dayStart, exporterLines, keptInEnvironment, levelOf, logsLeftOut, refused, serviceLines, serviceRefused } from './telemetry.ts';

test('an application sends each signal to its own address under the project, at the factory as the page reached it', () => {
  assert.deepEqual(addresses('http://127.0.0.1:7700', '/api/otlp/shop'), [
    'http://127.0.0.1:7700/api/otlp/shop/v1/traces',
    'http://127.0.0.1:7700/api/otlp/shop/v1/metrics',
    'http://127.0.0.1:7700/api/otlp/shop/v1/logs',
  ]);
});

test('an exporter is given the endpoint, the key as a bearer header and the protocol', () => {
  assert.deepEqual(exporterLines('http://f', '/api/otlp/shop', 'abc'), [
    'OTEL_EXPORTER_OTLP_ENDPOINT=http://f/api/otlp/shop',
    'OTEL_EXPORTER_OTLP_HEADERS=Authorization=Bearer%20abc',
    'OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf',
  ]);
});

test('a number of the setting is a whole number at least its least, said in a sentence otherwise', () => {
  const cases: [Parameters<typeof refused>[0], string, string | null][] = [
    ['events_per_minute', '60', null],
    ['events_per_minute', ' 1 ', null],
    ['events_per_minute', '0', 'Events a minute is at least 1 events'],
    ['events_per_minute', '1.5', 'Events a minute is a whole number of events'],
    ['written_per_minute', '1023', 'Written a minute is at least 1,024 bytes'],
    ['received_per_minute', '', 'Received a minute is a whole number of bytes'],
    ['received_per_minute', '99999999999999999999', 'Received a minute is too large'],
    ['tables_per_signal', '0', 'Tables a signal is at least 1 tables'],
    ['tables_per_signal', '51', 'Tables a signal is at most 50'],
  ];
  for (const [field, text, said] of cases) assert.equal(refused(field, text), said, `${field} ${text}`);
});

test('a level the daemon says is the choice of its name, warn where it is none', () => {
  assert.equal(levelOf('WARN'), 'warn');
  assert.equal(levelOf('Info'), 'info');
  assert.equal(levelOf('loud'), 'warn');
});

test('a service key is made for a service named in letters, digits, -, _ and ., at most 100 of them', () => {
  for (const fits of ['', 'checkout', 'frontend-proxy', 'my_service.web', 'a'.repeat(100)]) assert.equal(serviceRefused(fits), null, fits);
  for (const wrong of ['check out', 'unknown_service:java', 'a/b', 'a'.repeat(101)]) assert.notEqual(serviceRefused(wrong), null, wrong);
});

test('a service’s exporter is given the project’s lines and the service it sends as', () => {
  assert.deepEqual(serviceLines('http://f', '/api/otlp/shop', 'abc', 'checkout'), [
    'OTEL_EXPORTER_OTLP_ENDPOINT=http://f/api/otlp/shop',
    'OTEL_EXPORTER_OTLP_HEADERS=Authorization=Bearer%20abc',
    'OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf',
    'OTEL_SERVICE_NAME=checkout',
  ]);
});

test('a capture is kept 1 to 30 days and at most a whole number of MiB a day, at least 1, said in a sentence otherwise', () => {
  assert.equal(captureRefused('7', '64'), null);
  assert.match(captureRefused('0', '64') ?? '', new RegExp('1 to 30'));
  assert.match(captureRefused('31', '64') ?? '', new RegExp('1 to 30'));
  assert.match(captureRefused('2.5', '64') ?? '', new RegExp('1 to 30'));
  assert.match(captureRefused('7', '0') ?? '', new RegExp('at least 1'));
  assert.match(captureRefused('7', 'lots') ?? '', new RegExp('MiB'));
});

test('a day picked for a window of captures is its start in UTC, and none where nothing is picked', () => {
  assert.equal(dayStart('2026-12-07'), Date.UTC(2026, 11, 7));
  assert.equal(dayStart(''), undefined);
  assert.equal(dayStart('not a day'), undefined);
});

test('an address breaks only after a run of slashes, and a line of an exporter after each = and a space written %20, never inside a word', () => {
  assert.deepEqual(breakParts('http://127.0.0.1:7700/api/otlp/my-shop/v1/traces'), ['http://', '127.0.0.1:7700/', 'api/', 'otlp/', 'my-shop/', 'v1/', 'traces']);
  assert.deepEqual(breakParts('OTEL_EXPORTER_OTLP_HEADERS=Authorization=Bearer%20mw_abc'), ['OTEL_EXPORTER_OTLP_HEADERS=', 'Authorization=', 'Bearer%20', 'mw_abc']);
  assert.deepEqual(breakParts('OTEL_EXPORTER_OTLP_ENDPOINT=https://f.example/api/otlp/shop'), ['OTEL_EXPORTER_OTLP_ENDPOINT=', 'https://', 'f.example/', 'api/', 'otlp/', 'shop']);
  assert.deepEqual(breakParts('mw_9f8e7d6c5b4a'), ['mw_9f8e7d6c5b4a'], 'a key is one part');
  assert.deepEqual(breakParts('a/'), ['a/']);
  assert.deepEqual(breakParts(''), []);
});

test('what is said of the logs a level leaves out: each less severe one by name, and nothing where none is (card 1183)', () => {
  assert.equal(
    logsLeftOut('warn'),
    'Logs are kept from warn up: trace, debug and info logs are left out as they come and never kept. To keep them, give a logs table a lower level, in its gear at Telemetry.',
  );
  assert.equal(logsLeftOut('debug'), 'Logs are kept from debug up: trace logs are left out as they come and never kept. To keep them, give a logs table a lower level, in its gear at Telemetry.');
  assert.equal(logsLeftOut('trace'), null);
  assert.equal(logsLeftOut('loud'), logsLeftOut('warn'), 'a level it does not know is warn, as the daemon reads it');
});

test('a key kept in an environment is a secret its builder hands as the exporter reads it, beside the address as variables (card 1183)', () => {
  assert.deepEqual(keptInEnvironment('http://127.0.0.1:7700', '/api/otlp/shop', 'mwk_abc'), {
    secret: { name: 'otel-exporter-headers', value: 'Authorization=Bearer%20mwk_abc', builder: 'OTEL_EXPORTER_OTLP_HEADERS' },
    vars: { OTEL_EXPORTER_OTLP_ENDPOINT: 'http://127.0.0.1:7700/api/otlp/shop', OTEL_EXPORTER_OTLP_PROTOCOL: 'http/protobuf' },
  });
  // A service's key is kept under a name of its own, and says the service its key sends as.
  assert.deepEqual(keptInEnvironment('http://127.0.0.1:7700', '/api/otlp/shop', 'mwk_def', 'checkout'), {
    secret: { name: 'otel-exporter-headers-checkout', value: 'Authorization=Bearer%20mwk_def', builder: 'OTEL_EXPORTER_OTLP_HEADERS' },
    vars: { OTEL_EXPORTER_OTLP_ENDPOINT: 'http://127.0.0.1:7700/api/otlp/shop', OTEL_EXPORTER_OTLP_PROTOCOL: 'http/protobuf', OTEL_SERVICE_NAME: 'checkout' },
  });
});
