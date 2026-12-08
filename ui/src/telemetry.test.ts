import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addresses, exporterLines, levelOf, refused, serviceLines, serviceRefused } from './telemetry.ts';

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
