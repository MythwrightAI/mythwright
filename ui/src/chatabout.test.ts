import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Channel } from './api.ts';
import { chatChannels, contextLine, tableDoc, withContext } from './chatabout.ts';

const ada = { actor: 'user:ada', scopes: ['channels:write'], owner: false };
const channel = (name: string, more: Partial<Channel> = {}) => ({ id: `c-${name}`, name, project: null, members: [{ actor: 'user:ada' }], ...more }) as unknown as Channel;

test('the channels offered are those one may write in, the table’s project’s first, then the rest by name', () => {
  const all = [channel('zeta'), channel('general'), channel('aisles', { project: 'shop' }), channel('old', { archived: { at: 1, by: 'x', name: 'old' } }), channel('dm', { conversation: true, kept: true })];
  assert.deepEqual(chatChannels(all, 'shop', ada, '').map((one) => one.name), ['aisles', 'general', 'zeta']);
  // Somebody who may write in no channel is offered none.
  assert.deepEqual(chatChannels(all, 'shop', { ...ada, scopes: ['channels:read'] }, ''), []);
});

test('what is typed finds the channels whose name holds it, a # before it or not', () => {
  const all = [channel('general'), channel('aisles', { project: 'shop' })];
  assert.deepEqual(chatChannels(all, 'shop', ada, '#gen').map((one) => one.name), ['general']);
  assert.deepEqual(chatChannels(all, 'shop', ada, 'ISLE').map((one) => one.name), ['aisles']);
});

test('a private channel is offered only to somebody in it', () => {
  const kept = channel('kept1', { kept: true, title: 'Buyers', members: [{ actor: 'user:bo' }] } as Partial<Channel>);
  assert.deepEqual(chatChannels([kept], 'shop', ada, ''), []);
});

test('a message sent from the part names the table as its context: a link at its view, its address and its filter', () => {
  const looked = { project: 'shop', name: 'stock', title: 'Shop stock', path: '/shop/stock#Open', view: 'Open', filter: ['Status is doing'] };
  assert.equal(tableDoc('shop', 'stock'), 'table:shop/stock');
  assert.equal(contextLine(looked), 'About [Shop stock](/shop/stock#Open) (`table:shop/stock`, its view Open, filtered to Status is doing)');
  assert.equal(withContext('  How is it?  ', { ...looked, filter: [] }), 'How is it?\n\nAbout [Shop stock](/shop/stock#Open) (`table:shop/stock`, its view Open)');
});
