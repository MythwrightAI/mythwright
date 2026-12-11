import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fromOf, heard, inboxCalled } from './inbox.ts';
import type { Line } from './inbox.ts';
import { choiceSaid, kindsListed, opensNotice } from './noticeof.ts';
import type { Kind } from './noticeof.ts';

const ME = 'user:acct_mira';

function notice(id: string, about: string, over: Partial<Line> = {}): Line {
  return { id, owner: ME, kind: 'notice', about, place: about, from: 'user:acct_odo', why: 'card.added', says: 'Odo added it', count: 1, created: 10, raised: 10, read: null, away: null, project: 'shop', ...over };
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

test('a notice is a line of the box: told, it is read for and counted with every other line, and read as any', () => {
  const lines = [notice('a', 'card:shop-1'), notice('b', 'card:shop-2')];
  // One count of what waits, whatever kind of line was told: there is no bell's count beside it (card 1307).
  const told = { topic: 'inbox.told', data: { owner: ME, line: 'c', unread: 5 } };
  assert.deepEqual(heard(lines, 2, ME, told, 99), { lines, unread: 5, again: true });
  const read = heard(lines, 5, ME, { topic: 'inbox.read', data: { owner: ME, lines: ['a'], unread: 4 } }, 99);
  assert.deepEqual([read.lines[0]!.read, read.lines[1]!.read, read.unread], [99, null, 4]);
  const away = heard(lines, 5, ME, { topic: 'inbox.away', data: { owner: ME, lines: ['b'], unread: 4 } }, 99);
  assert.deepEqual(away.lines.map((one) => one.id), ['a']);
  // Somebody else's box says nothing of hers.
  assert.deepEqual(heard(lines, 2, ME, { topic: 'inbox.read', data: { owner: 'user:acct_nell', lines: ['a'], unread: 0 } }, 99), { lines, unread: 2, again: false });
  // Its words say who did what: it is from no one person in the box's head, and the rail counts it with the rest.
  assert.equal(fromOf(notice('n', 'card:shop-1')), 'Notice');
  assert.equal(inboxCalled(5), 'Inbox, 5 unread');
});

test('the kinds are listed those of an event first, and each switch says where it stands', () => {
  const kind = (over: Partial<Kind>): Kind => ({ kind: 'k', label: 'K', topic: 't', says: '', told: true, shipped: true, told_now: true, mine: null, project: null, ...over });
  const listed = kindsListed([kind({ kind: 'named', label: 'Somebody names you', topic: '' }), kind({ kind: 'mine', label: 'Mine', shipped: false }), kind({ kind: 'card.added', label: 'A card is added' })]);
  assert.deepEqual(listed.map((one) => one.kind), ['card.added', 'mine', 'named']);
  assert.equal(choiceSaid(kind({ mine: false })), 'you chose');
  assert.equal(choiceSaid(kind({ project: false })), 'the project chose');
  assert.equal(choiceSaid(kind({ told: false })), 'off unless you say');
});
