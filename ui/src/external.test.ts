import assert from 'node:assert/strict';
import { test } from 'node:test';
import { didOf, externalDoing, givenTo, inHand, isAway, isExternal, joinCommand, markOf, nameOf, offeredScopes, presenceOf, presenceSaid, standingOf, within } from './external.ts';
import type { Outside, Said } from './external.ts';

const NOW = Date.UTC(2026, 10, 20, 12, 0, 0);
const HOUR = 3_600_000;
const columns = ['backlog', 'ready', 'doing', 'review', 'done'];
const card = (id: string, status: string, assignee: string | null = 'agent:walls', updated?: number) => ({ id, status, assignee, ...(updated === undefined ? {} : { updated }) });
const walls = (more: Partial<Outside> = {}): Outside => ({ name: 'walls', adapter: 'external', active: true, external: { joined: true, invited_until: null, connected: NOW - HOUR }, ...more });

test('an agent is external by what its slot says runs it', () => {
  assert.equal(isExternal({ adapter: 'external' }), true);
  assert.equal(isExternal({ adapter: 'builtin' }), false);
  assert.equal(isExternal(null), false);
});

test('a card is in hand where it is given to the agent and in Doing, the card changed last first', () => {
  const board = {
    columns: ['backlog', 'ready', 'doing', 'review', 'staging', 'done'],
    items: [
      card('shop-1', 'backlog'),
      card('shop-2', 'ready'),
      card('shop-3', 'doing', 'agent:walls', 10),
      card('shop-4', 'review'),
      card('shop-5', 'done'),
      card('shop-6', 'doing', 'agent:helper'),
      card('shop-7', 'doing', null),
      card('shop-8', 'gone'),
      card('shop-9', 'staging'),
      card('shop-10', 'doing', 'agent:walls', 30),
      card('shop-11', 'doing', 'agent:walls', 20),
    ],
  };
  // Staging and Review wait on somebody else, Ready on being taken (card 1459): the latest taken up first.
  assert.deepEqual(
    inHand(board, 'walls').map((one) => one.id),
    ['shop-10', 'shop-11', 'shop-3'],
  );
  // Only in Staging: nothing in hand, so it is not said to be working.
  assert.deepEqual(inHand({ columns: board.columns, items: Array.from({ length: 180 }, (_, at) => card(`shop-${at + 20}`, 'staging')) }, 'walls'), []);
  // A board with no Doing has in hand what is past its first column and not in its last.
  assert.deepEqual(
    inHand({ columns: ['todo', 'making', 'checking', 'shipped'], items: [card('b-1', 'todo'), card('b-2', 'making'), card('b-3', 'checking'), card('b-4', 'shipped')] }, 'walls').map((one) => one.id),
    ['b-2', 'b-3'],
  );
  // Given, and not done: the one nobody has begun with them.
  assert.deepEqual(
    givenTo(board, 'walls').map((one) => one.id),
    ['shop-1', 'shop-2', 'shop-3', 'shop-4', 'shop-8', 'shop-9', 'shop-10', 'shop-11'],
  );
  // A board of two columns has a first and a last and nothing between; one that was not read has nothing.
  assert.deepEqual(inHand({ columns: ['todo', 'done'], items: [card('a-1', 'todo'), card('a-2', 'done')] }, 'walls'), []);
  assert.deepEqual(inHand(null, 'walls'), []);
  assert.deepEqual(givenTo(undefined, 'walls'), []);
  // A person of the same name is not the agent.
  assert.deepEqual(inHand({ columns, items: [card('shop-1', 'doing', 'user:walls')] }, 'walls'), []);
});

test('how it stands is whether it has joined and whether an invitation still waits', () => {
  assert.equal(standingOf(walls(), NOW), 'joined · connected');
  assert.equal(standingOf(walls({ external: { joined: false, invited_until: NOW + HOUR } }), NOW), 'invited · has yet to join');
  assert.equal(standingOf(walls({ external: { joined: true, invited_until: NOW + HOUR, connected: NOW - HOUR } }), NOW), 'joined · invited again · connected');
  // An invitation that has stopped working waits for nobody.
  assert.equal(standingOf(walls({ external: { joined: false, invited_until: NOW - 1 } }), NOW), 'not joined');
  assert.equal(standingOf(walls({ external: { joined: false, invited_until: null } }), NOW), 'not joined');
  // A daemon that says nothing of it, and one that is stopped whatever else is said.
  assert.equal(standingOf(walls({ external: undefined }), NOW), 'not joined');
  assert.equal(standingOf(walls({ active: false }), NOW), 'stopped');
});

test('what it is doing is the card it has in hand, and otherwise how it stands', () => {
  assert.deepEqual(externalDoing(walls(), [card('shop-3', 'doing')], NOW), { state: 'working', words: 'working on shop-3' });
  assert.deepEqual(externalDoing(walls(), [card('shop-3', 'doing'), card('shop-4', 'review'), card('shop-9', 'doing')], NOW).words, 'working on shop-3 and 2 more');
  assert.deepEqual(externalDoing(walls(), [], NOW), { state: 'idle', words: 'joined · connected' });
  // Ten in Doing and 180 in Staging: the ten, the latest taken named (card 1459).
  const ten = Array.from({ length: 10 }, (_, at) => card(`m-${at + 1}`, 'doing', 'agent:walls', at));
  const waiting = Array.from({ length: 180 }, (_, at) => card(`m-${at + 100}`, 'staging'));
  const held = inHand({ columns: ['backlog', 'ready', 'doing', 'review', 'staging', 'done'], items: [...ten, ...waiting] }, 'walls');
  assert.equal(externalDoing(walls(), held, NOW).words, 'working on m-10 and 9 more');
  assert.deepEqual(externalDoing(walls({ external: { joined: false, invited_until: null } }), [], NOW), { state: 'idle', words: 'not joined' });
  // Stopped, whatever card says it.
  assert.deepEqual(externalDoing(walls({ active: false }), [card('shop-3', 'doing')], NOW), { state: 'stopped', words: 'stopped' });
});

test('how long an invitation works is said as the command line says it', () => {
  assert.equal(within(NOW + HOUR, NOW), 'the next hour');
  assert.equal(within(NOW + 12 * HOUR, NOW), 'the next 12 hours');
  assert.equal(within(NOW + 24 * HOUR, NOW), 'the next 24 hours');
  assert.equal(within(NOW + 72 * HOUR, NOW), 'the next 3 days');
  assert.equal(within(NOW + 14 * 24 * HOUR, NOW), 'the next 14 days');
});

test('a new one is offered what an agent usually holds, as far as whoever invites holds it', () => {
  const usual = ['projects', 'board', 'blueprints:read', 'search'];
  assert.deepEqual(offeredScopes(usual, ['*']), usual);
  assert.deepEqual(offeredScopes(usual, ['agents', 'board', 'blueprints']), ['board', 'blueprints:read']);
  assert.deepEqual(offeredScopes(usual, ['agents', 'board:read']), []);
});

test('a name is what the daemon makes of it, and the command that joins says where', () => {
  assert.equal(nameOf('Walls 2'), 'walls-2');
  assert.equal(nameOf('  --Outer_Gate!! '), 'outer-gate');
  assert.equal(nameOf('!!'), '');
  assert.equal(joinCommand('mw', 'http://127.0.0.1:7700'), 'mw agent join --url http://127.0.0.1:7700');
});

test('what it did is what says it did it: its moves, what it took and said, and nothing of anybody else', () => {
  let seq = 0;
  const said = (topic: string, actor: string, data: Record<string, unknown>): Said => ({ seq: (seq += 1), ts: NOW + seq, topic, source: { actor }, data });
  const events = [
    said('channel.message', 'agent:walls', { author: 'agent:walls', channel: 'c1', body: 'The gate is hung.' }),
    said('record.commented', 'agent:walls', { id: 'shop-3', body: 'Hinges are on.' }),
    said('board.item.moved', 'agent:walls', { id: 'shop-3', from: 'backlog', to: 'doing' }),
    said('board.item.updated', 'agent:walls', { id: 'shop-3', assignee: 'agent:walls', changed: ['assignee'] }),
    said('board.item.updated', 'agent:walls', { id: 'shop-3', assignee: 'agent:walls', changed: ['title'] }),
    said('board.item.created', 'agent:walls', { id: 'shop-9' }),
    // Somebody else's, about a card of its own; a channel the page has not read; and what is nothing it did.
    said('board.item.moved', 'user:ada', { id: 'shop-3', from: 'doing', to: 'done' }),
    said('channel.message', 'agent:walls', { author: 'agent:walls', channel: 'c9', body: 'Elsewhere.' }),
    said('channel.message', 'agent:walls', { author: 'user:ada', channel: 'c1', body: '@walls and the latch?' }),
    said('agent.slot.joined', 'agent:walls', { slot: 'walls' }),
  ];
  const named = (id: string) => (id === 'c1' ? 'yard' : null);
  assert.deepEqual(
    didOf(events, 'walls', named).map((one) => one.words),
    ['said in #yard: The gate is hung.', 'said on shop-3: Hinges are on.', 'moved shop-3 from backlog to doing', 'took shop-3', 'changed shop-3', 'added shop-9', 'said in a channel: Elsewhere.'],
  );
  assert.deepEqual(didOf(events, 'helper', named), []);
});


test('one that has joined is connected while a stream is open under its credential, and otherwise away, with when it last was', () => {
  const away = (external: Partial<NonNullable<Outside['external']>>) => walls({ external: { joined: true, invited_until: null, ...external } });
  assert.equal(standingOf(away({ connected: null, last_connected: NOW - 3 * HOUR }), NOW), 'joined · away, last connected 3h ago');
  assert.equal(standingOf(away({ connected: null, last_connected: NOW - 20 * 60_000 }), NOW), 'joined · away, last connected 20m ago');
  // Connected when the factory stopped without a word: when it left is not known, only that it was until then.
  assert.equal(standingOf(away({ last_connected: NOW - 2 * HOUR, until_stopped: true }), NOW), 'joined · away, last connected 2h ago until the factory stopped');
  // Joined and never connected; and a daemon that says nothing of it, which is the same.
  assert.equal(standingOf(away({ connected: null, last_connected: null }), NOW), 'joined · away, never connected');
  assert.equal(standingOf(away({}), NOW), 'joined · away, never connected');
  assert.equal(presenceOf(null, NOW), 'away, never connected');
  // Not joined, or stopped: nothing is said of being connected, which it cannot be.
  assert.equal(standingOf(walls({ external: { joined: false, invited_until: null, last_connected: NOW - HOUR } }), NOW), 'not joined');
  assert.equal(standingOf(walls({ active: false }), NOW), 'stopped');
  // Away is what a channel's members mark, and only of one joined and in.
  assert.equal(isAway(away({ connected: null })), true);
  assert.equal(isAway(walls()), false);
  assert.equal(isAway(walls({ active: false })), false);
  assert.equal(isAway(walls({ external: { joined: false, invited_until: null } })), false);
});

test('its card says what being connected or away means for whoever reads it', () => {
  assert.equal(presenceSaid(walls(), NOW), 'Connected: it is following what the factory tells it');
  assert.equal(
    presenceSaid(walls({ external: { joined: true, invited_until: null, last_connected: NOW - 3 * HOUR } }), NOW),
    'Away, last connected 3h ago: nothing answers what is said to it until it connects again',
  );
  assert.equal(presenceSaid(walls({ external: { joined: true, invited_until: null } }), NOW), 'Away, never connected: nothing answers what is said to it until it connects again');
  assert.equal(presenceSaid(walls({ external: { joined: false, invited_until: null } }), NOW), null);
  assert.equal(presenceSaid(walls({ active: false }), NOW), null);
});

test('one that asks with no stream open reads as working, not away, and says when it last was (card 1490)', () => {
  const at = (external: Partial<NonNullable<Outside['external']>>) => walls({ external: { joined: true, invited_until: null, connected: null, ...external } });
  assert.equal(standingOf(at({ working: NOW - 2 * 60_000, last_connected: NOW - 2 * 24 * HOUR }), NOW), 'joined · working');
  assert.equal(isAway(at({ working: NOW - 2 * 60_000 })), false);
  assert.equal(presenceSaid(at({ working: NOW - 2 * 60_000 }), NOW), 'Working: it asked the factory something 2m ago, and reads what is said to it as it works');
  // Connected stands over working: a stream open says more.
  assert.equal(standingOf(at({ connected: NOW - HOUR, working: NOW - 60_000 }), NOW), 'joined · connected');
  // Away again, it says when it was last working where that was later than when it was last connected.
  assert.equal(standingOf(at({ last_worked: NOW - 20 * 60_000, last_connected: NOW - 2 * 24 * HOUR }), NOW), 'joined · away, last working 20m ago');
  assert.equal(standingOf(at({ last_worked: NOW - 3 * HOUR, last_connected: NOW - HOUR }), NOW), 'joined · away, last connected 1h ago');
  assert.equal(isAway(at({ last_worked: NOW - 20 * 60_000 })), true);
  // What a channel's members mark beside it.
  assert.equal(markOf(at({ working: NOW - 60_000 })), 'working');
  assert.equal(markOf(at({ last_worked: NOW - 20 * 60_000 })), 'away');
  assert.equal(markOf(at({ connected: NOW - HOUR, working: NOW - 60_000 })), null);
  assert.equal(markOf(walls({ active: false })), null);
});
