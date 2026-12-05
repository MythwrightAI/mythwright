import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Secret } from './api.ts';
import { unsetForAgent, unsetForProject, unsetOf } from './needskey.ts';

const secret = (name: string, kept: boolean, named: Partial<Secret['named']> = {}): Secret => ({
  name,
  set: kept ? 1 : null,
  set_by: kept ? 'Ada' : null,
  kept,
  named: { agents: [], services: [], instances: [], ...named },
});
const all = [
  secret('STRIPE_KEY', false, { agents: [{ name: 'shop-worker', project: 'shop', variable: 'STRIPE', active: true }] }),
  secret('RIOT_KEY', false, { instances: [{ id: 'in_1', blueprint: 'std/fill@2', key: 'k', project: 'bigleagues' }], services: [{ name: 'crawler', instance: 'in_2', project: 'bigleagues', variable: 'RIOT' }] }),
  secret('REPO_TOKEN', true, { agents: [{ name: 'shop-worker', project: 'shop', variable: 'TOKEN', active: true }] }),
];

test('what needs a key is what is named and not kept', () => {
  assert.deepEqual(unsetOf(all).map((one) => one.name), ['STRIPE_KEY', 'RIOT_KEY']);
});

test('an agent needs the keys it is handed that nobody set, and none that are set', () => {
  assert.deepEqual(unsetForAgent(unsetOf(all), 'shop-worker').map((one) => one.name), ['STRIPE_KEY']);
  assert.deepEqual(unsetForAgent(unsetOf(all), 'nobody'), []);
});

test('a project needs what its agents, services and running instances name, each said by what names it', () => {
  const needs = unsetForProject(unsetOf(all), 'bigleagues');
  assert.deepEqual(needs.map((one) => [one.secret.name, one.by]), [['RIOT_KEY', ['the service crawler, as RIOT', 'std/fill, which is running']]]);
  assert.deepEqual(unsetForProject(unsetOf(all), 'shop').map((one) => one.secret.name), ['STRIPE_KEY']);
  assert.deepEqual(unsetForProject(unsetOf(all), 'elsewhere'), []);
});
