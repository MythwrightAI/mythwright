import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { groupsOf, holdsKnown, loses, losesSaid, toggled, whence, whenceSaid } from './heldby.ts';
import type { PeopleGroup } from './peoplegroups.ts';

const group = (id: string, name: string, members: string[], holds?: string[]): PeopleGroup => ({ id, name, members, holds, created: 0 });

const reviewers = group('grp_1', 'Reviewers', ['agent:checker', 'user:acct_g'], ['board:read', 'search']);
const deploys = group('grp_2', 'deploys', ['agent:checker'], ['environments:secrets', 'search']);
const others = group('grp_3', 'others', ['agent:else'], ['admin']);

test('the groups somebody is in, by name, and whether what they hold is known to whoever reads', () => {
  assert.deepEqual(groupsOf('agent:checker', [others, reviewers, deploys]).map((one) => one.name), ['deploys', 'Reviewers']);
  assert.deepEqual(groupsOf('user:nobody', [reviewers]), []);
  assert.equal(holdsKnown([reviewers, deploys]), true);
  assert.equal(holdsKnown([reviewers, group('grp_4', 'unsaid', [])]), false, 'what a group holds is told to whoever manages the factory alone');
});

test('each scope held says whether it is its own and which groups give it', () => {
  const rows = whence(['board', 'channels:read'], [reviewers, deploys]);
  assert.deepEqual(rows, [
    { scope: 'board', own: true, by: [] },
    { scope: 'channels:read', own: true, by: [] },
    { scope: 'board:read', own: true, by: ['Reviewers'] },
    { scope: 'search', own: false, by: ['Reviewers', 'deploys'] },
    { scope: 'environments:secrets', own: false, by: ['deploys'] },
  ]);
  assert.equal(whenceSaid(rows[0]!, 'its own'), 'its own');
  assert.equal(whenceSaid(rows[2]!, 'their own'), 'their own, and Reviewers');
  assert.equal(whenceSaid(rows[3]!, 'its own'), 'Reviewers, deploys');
});

test('taking somebody out of a group takes what nothing else they hold gives', () => {
  const groups = [reviewers, deploys];
  assert.deepEqual(loses(deploys, ['board'], groups), ['environments:secrets'], 'search is given by Reviewers too');
  assert.deepEqual(loses(reviewers, ['board'], groups), [], 'board:read is its own, search is deploys’ too');
  assert.deepEqual(loses(reviewers, [], [reviewers]), ['board:read', 'search']);
  assert.equal(losesSaid([]), 'Leaving it takes nothing: everything it gives is held otherwise too.');
  assert.equal(losesSaid(['environments:secrets']), 'Leaving it takes environments:secrets.');
});

test('a group is chosen at the door once, and taken out again', () => {
  assert.deepEqual(toggled([], 'grp_1', true), ['grp_1']);
  assert.deepEqual(toggled(['grp_1'], 'grp_1', true), ['grp_1']);
  assert.deepEqual(toggled(['grp_1', 'grp_2'], 'grp_1', false), ['grp_2']);
});
