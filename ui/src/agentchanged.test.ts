import assert from 'node:assert/strict';
import { test } from 'node:test';
import { changeable, maySaid, runsOnSaid, wallSaid, webSaid, worksOnSaid } from './agentchanged.ts';
import { closedOf } from './agentedit.ts';
import type { Setup } from './agentedit.ts';

const slot = { name: 'maker', adapter: 'stand', model: null, project: 'shop', instructions: '', scopes: ['board'], permission_mode: 'edit', wall: true, web: false, active: true };
const OWNER = ['admin', 'agents', 'blueprints', 'board', 'shell', 'secrets'];
const MEMBER = ['agents', 'blueprints', 'board'];
const HAND: Setup = { kind: 'hand' };

test('whoever may change an agent added by hand may change each of its lines where it is shown, and nobody else any', () => {
  const lines = (what: typeof slot & { held_by?: string }, setup: Setup, scopes: string[], kind = 'user', id = 'ada') =>
    [...changeable(what, setup, closedOf(what, setup, { kind, id, scopes }), scopes)].sort().join(' ');
  // Each case: what of the agent, its setup, what the reader holds, and the lines open to them.
  const cases: [string, typeof slot & { held_by?: string }, Setup, string[], string][] = [
    ['the owner, every line', slot, HAND, OWNER, 'may runs sees web works'],
    ['a member, all but what shows it more of this device', slot, HAND, MEMBER, 'may runs works'],
    ['a member, of one with no wall, none: it is changed by whoever holds shell', { ...slot, wall: false, web: true }, HAND, MEMBER, ''],
    ['the owner, of one with no wall, every line', { ...slot, wall: false, web: true }, HAND, OWNER, 'may runs sees web works'],
    ['who holds less than it does, none', { ...slot, scopes: ['board', 'shell'] }, HAND, MEMBER, ''],
    ['who may not change agents, none', slot, HAND, ['board'], ''],
    ['a fleet’s, none: its row is its settings', { ...slot, held_by: 'role-shop-agents-2' }, { kind: 'row', table: 'agents', record: 'shop-agents-2' }, OWNER, ''],
    ['one something else brings up, none', { ...slot, held_by: 'other' }, { kind: 'brought', by: 'other' }, OWNER, ''],
  ];
  for (const [what, one, setup, scopes, open] of cases) assert.equal(lines(one, setup, scopes), open, what);
  // An agent never changes its own.
  assert.equal(lines(slot, HAND, OWNER, 'agent', 'maker'), '');
});

test('a change of model is said to carry its conversations on from its next turn, and another program to begin them afresh', () => {
  const model = runsOnSaid('maker', { program: 'Stand', model: 'Otter 5.5' }, { program: 'Stand', model: 'Quick' });
  assert.deepEqual(model, [
    'From its next turn maker runs on Stand on Quick. A turn in hand goes on as it began.',
    'What it remembers of each conversation carries over: its program is handed the same conversation again.',
    'On a card whose Members name a model for it, its turns there keep that model.',
  ]);
  const none = runsOnSaid('maker', { program: 'Stand', model: 'Otter 5.5' }, { program: 'Stand', model: null });
  assert.equal(none[0], 'From its next turn maker runs on Stand, naming no model: its program runs whatever it is set to use. A turn in hand goes on as it began.');
  const program = runsOnSaid('maker', { program: 'Stand', model: 'Otter 5.5' }, { program: 'Other', model: 'Big' }, { from: 'full', to: 'edit', means: 'change files where it works' });
  assert.deepEqual(program, [
    'From its next turn maker runs on Other on Big. A turn in hand goes on as it began.',
    'Its conversations begin afresh: what Stand remembered of them is not handed to Other.',
    'Other cannot be held to full, so it may do edit: change files where it works.',
  ]);
  assert.equal(runsOnSaid('maker', { program: 'Stand', model: null }, { program: 'Built-in', model: null }, undefined, true)[0], 'From its next turn maker runs on Built-in. A turn in hand goes on as it began.');
});

test('leave to do anything, no wall and the web are said with what they let its program do', () => {
  assert.deepEqual(maySaid('read', 'look, and change nothing', true), ['From its next turn its program may do read: look, and change nothing. A turn in hand keeps what it began with.']);
  const walled = maySaid('full', 'anything, unasked', true);
  assert.equal(walled.length, 3);
  assert.match(walled[2] ?? '', /^Behind its wall that is its work and a home of its own/);
  assert.match(maySaid('full', 'anything, unasked', false)[2] ?? '', /their keys, the sign-in of the person at the client, the factory’s own secret, every other resource group\.$/);
  const off = wallSaid(false, true, true);
  assert.match(off[0] ?? '', /^From its next turn its program is started with no wall, seeing this device as whoever runs the daemon does: it could read what they can, their keys.*, and, let do anything unasked, change it\.$/);
  assert.match(off[1] ?? '', /each conversation begins afresh/);
  assert.equal(wallSaid(true, false, true).length, 2);
  assert.match(wallSaid(true, false, false)[1] ?? '', /^This factory holds no walls/);
  assert.deepEqual(webSaid(true, false), ['From its next turn its program may use the web unasked: search it and fetch pages.']);
  assert.equal(webSaid(false, true).length, 2);
});

test('a move to another project is said with what becomes of its conversations held in the old folder', () => {
  assert.deepEqual(worksOnSaid('Shop', 'Cafe', true), [
    'From its next piece of work its wall shows its program Cafe’s folder, and it is listed under Cafe.',
    'What its program remembers of a conversation is kept with the folder it was held in, so the conversations held in Shop’s folder begin afresh where it works now.',
    'Nothing else of it changes: it holds what it held. One with work in hand is not moved until that is over.',
  ]);
  assert.match(worksOnSaid(null, null, false)[0] ?? '', /a home of its own and no resource group’s folder/);
  assert.match(worksOnSaid('Shop', null, false)[2] ?? '', /and it stays stopped\./);
});
