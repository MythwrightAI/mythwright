import assert from 'node:assert/strict';
import { test } from 'node:test';
import { onceIn, opensWith } from './opened.ts';

test('a link’s secret is read from after its `#once=`, and nothing else is taken for one', () => {
  assert.equal(onceIn('#once=once_abc123'), 'once_abc123');
  assert.equal(onceIn(''), null);
  assert.equal(onceIn('#newest'), null);
  assert.equal(onceIn('#once='), null);
  assert.equal(onceIn('#once=once_abc"<script>'), null);
});

test('what opens the client signed in is the factory’s own command, by its profile where it has one', () => {
  assert.equal(opensWith('mw'), 'mw open');
  assert.equal(opensWith('mw', 'dev1'), 'mw --profile dev1 open');
  // Read from another machine, by its profile, as the address is not this machine's.
  assert.equal(opensWith('mw', 'dev1', { hostname: 'shop.local', port: '7700', protocol: 'http:' }), 'mw --profile dev1 open');
});

test('read on this machine, what opens the client is told the factory by its address, so whatever home it is run with', () => {
  assert.equal(opensWith('mw', 'staging', { hostname: '127.0.0.1', port: '7760', protocol: 'http:' }), 'mw open --url http://127.0.0.1:7760');
  assert.equal(opensWith('mw', null, { hostname: 'localhost', port: '7700', protocol: 'http:' }), 'mw open --url http://127.0.0.1:7700');
});
