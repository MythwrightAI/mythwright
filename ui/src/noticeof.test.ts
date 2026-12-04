import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Line } from './inbox.ts';
import { choiceSaid, heardOnBell, kindsListed, opensNotice } from './noticeof.ts';
import type { Kind } from './noticeof.ts';

const ME = 'user:acct_mira';

function notice(id: string, about: string, over: Partial<Line> = {}): Line {
  return { id, owner: ME, kind: 'notice', about, place: about, from: 'user:acct_odo', why: 'card.added', says: 'Odo added it', count: 1, created: 10, raised: 10, read: null, away: null, bell: true, project: 'shop', ...over };
}

test('a notice opens what it is about: a card of its project, an environment of a project, a page, a run, the releases', () => {
  assert.deepEqual(opensNotice(notice('a', 'card:shop-4')), { kind: 'card', id: 'shop-4', project: 'shop' });
  assert.deepEqual(opensNotice(notice('b', 'environment:shop/staging')), { kind: 'environment', project: 'shop', name: 'staging' });
  assert.deepEqual(opensNotice(notice('c', 'page:@-topics-12')), { kind: 'page', id: '@-topics-12' });
  assert.deepEqual(opensNotice(notice('d', 'run:run_7')), { kind: 'run', id: 'run_7' });
  // A new version running opens the notes of what is new.
  assert.deepEqual(opensNotice(notice('r', 'releases:0.4.0')), { kind: 'releases', id: '0.4.0' });
  // Nothing it can open, and a line that is no notice, open nothing here: the inbox's way opens the second.
  assert.equal(opensNotice(notice('e', '')), null);
  assert.equal(opensNotice(notice('f', 'spaceship:x')), null);
  assert.equal(opensNotice(notice('g', 'card:shop-4', { kind: 'named' })), null);
});

test('the bell takes its own count from what is said of the box, and is read again only for a line told on it', () => {
  const lines = [notice('a', 'card:shop-1'), notice('b', 'card:shop-2')];
  const told = (bell: boolean) => ({ topic: 'inbox.told', data: { owner: ME, line: 'c', unread: 5, notices: 3, bell } });
  assert.deepEqual(heardOnBell(lines, 2, ME, told(true), 99), { lines, unread: 3, again: true });
  assert.deepEqual(heardOnBell(lines, 2, ME, told(false), 99), { lines, unread: 3, again: false });
  const read = heardOnBell(lines, 2, ME, { topic: 'inbox.read', data: { owner: ME, lines: ['a'], unread: 5, notices: 1 } }, 99);
  assert.deepEqual([read.lines[0]!.read, read.lines[1]!.read, read.unread], [99, null, 1]);
  // Somebody else's box says nothing of hers.
  assert.deepEqual(heardOnBell(lines, 2, ME, { topic: 'inbox.read', data: { owner: 'user:acct_nell', lines: ['a'], notices: 0 } }, 99), { lines, unread: 2, again: false });
});

test('the kinds are listed those of an event first, and each switch says where it stands', () => {
  const kind = (over: Partial<Kind>): Kind => ({ kind: 'k', label: 'K', topic: 't', says: '', told: true, shipped: true, told_now: true, mine: null, project: null, ...over });
  const listed = kindsListed([kind({ kind: 'named', label: 'Somebody names you', topic: '' }), kind({ kind: 'mine', label: 'Mine', shipped: false }), kind({ kind: 'card.added', label: 'A card is added' })]);
  assert.deepEqual(listed.map((one) => one.kind), ['card.added', 'mine', 'named']);
  assert.equal(choiceSaid(kind({ mine: false })), 'you chose');
  assert.equal(choiceSaid(kind({ project: false })), 'the resource group chose');
  assert.equal(choiceSaid(kind({ told: false })), 'off unless you say');
});
