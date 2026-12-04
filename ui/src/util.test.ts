import assert from 'node:assert/strict';
import { test } from 'node:test';
import { actorKind, agentState, amount, conductorName, copyOf, found, initials, isBot, many, reorder } from './util.ts';

const tabs = ['home', 'channel', 'board', 'activity'];

test('a tab is put down before the one it is dropped on', () => {
  assert.deepEqual(reorder(tabs, 'activity', 'channel'), ['home', 'activity', 'channel', 'board']);
  assert.deepEqual(reorder(tabs, 'home', 'activity'), ['channel', 'board', 'home', 'activity']);
});

test('dropped past the last tab, it goes to the end', () => {
  assert.deepEqual(reorder(tabs, 'home', null), ['channel', 'board', 'activity', 'home']);
});

test('dropped on itself, or not a tab at all, nothing moves', () => {
  assert.equal(reorder(tabs, 'board', 'board'), tabs);
  assert.equal(reorder(tabs, 'nonesuch', 'home'), tabs);
});

test('an agent is working, ready to be asked, or not running', () => {
  assert.equal(agentState(false, { active: true }), 'idle');
  assert.equal(agentState(true, { active: true }), 'working');
  assert.equal(agentState(false, { active: false }), 'stopped');
  assert.equal(agentState(true, undefined), 'stopped', 'one with no slot is not running, whatever was last heard of it');
});

test('a search says how much it found, and that there may be more where it found as many as it asked for', () => {
  assert.equal(found(0, 30), 'No results');
  assert.equal(found(1, 30), '1 result');
  assert.equal(found(12, 30), '12 results');
  assert.equal(found(30, 30), '30 or more results');
});

test('an amount is written as what the daemon says it is of, whole once it is large', () => {
  assert.equal(amount(4.123, 'usd'), '$4.12');
  assert.equal(amount(0.5, 'usd'), '$0.50');
  assert.equal(amount(0.0421, 'usd'), '$0.0421');
  assert.equal(amount(0, 'usd'), '$0.00');
  assert.equal(amount(1_204_000, 'tokens'), '1,204,000');
  assert.equal(amount(100_333.3, 'tokens'), '100,333');
  assert.equal(amount(12.5, 'mb'), '12.50');
  assert.equal(amount(Number.NaN, 'usd'), '-');
});

test('a copy of a file goes beside it, called what it is called and that it is a copy, and ends as it did', () => {
  assert.equal(copyOf('docs/welcome.md', ['docs/welcome.md']), 'docs/welcome-copy.md');
  assert.equal(copyOf('notes.txt', []), 'notes-copy.txt');
  assert.equal(copyOf('docs/guides/how.to.md', []), 'docs/guides/how.to-copy.md');
});

test('a copy where there is one already is numbered, and a name with nothing after a dot is copied whole', () => {
  assert.equal(copyOf('docs/welcome.md', ['docs/welcome.md', 'docs/welcome-copy.md']), 'docs/welcome-copy-2.md');
  assert.equal(copyOf('docs/welcome.md', ['docs/welcome-copy.md', 'docs/welcome-copy-2.md']), 'docs/welcome-copy-3.md');
  assert.equal(copyOf('Makefile', []), 'Makefile-copy');
  assert.equal(copyOf('.env', []), '.env-copy');
});

test("a face shows the letters of somebody's name before what is said after it, and what the factory wrote for something is its bot's", () => {
  assert.equal(initials('Ada Lovelace'), 'AL');
  assert.equal(initials('conductor'), 'CO');
  assert.equal(initials('conductor · Build times'), 'CO');
  assert.equal(initials('conductor (Build times)'), 'CO');
  assert.equal(initials('Ada (with the key builder)'), 'AD');
  assert.equal(actorKind('system:Build times'), 'bot');
  assert.equal(actorKind('system'), 'system');
  assert.equal(actorKind('bot:conductor'), 'bot');
});

test("a project's conductor is a kind of its own, a bot as the factory's is, and named after its project and the bot", () => {
  assert.equal(actorKind('conductor:shop'), 'conductor');
  assert.equal(actorKind('conductor:@'), 'conductor');
  assert.ok(isBot('conductor') && isBot('bot'));
  assert.ok(!isBot('user') && !isBot('agent') && !isBot('council') && !isBot('system'));
  const named = (id: string) => ({ shop: 'Shop' })[id] ?? '';
  assert.equal(conductorName('conductor:shop', 'conductor', named), 'Shop conductor');
  assert.equal(conductorName('conductor:gone', 'foreman', named), 'gone foreman');
  assert.equal(conductorName('conductor:@', 'conductor', named), 'conductor');
});

test('several of a thing are called as people say them', () => {
  assert.deepEqual(['card', 'process', 'box', 'match', 'pipeline'].map(many), ['cards', 'processes', 'boxes', 'matches', 'pipelines']);
});
