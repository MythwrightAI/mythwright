import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { addableOf, GRANULAR, manages, membersOf, oneSaid, pageSaid, standardSaid } from './envmembers.ts';

const people = [
  { actor: 'user:ada', name: 'Ada' },
  { actor: 'user:grace', name: 'Grace' },
];

test('members are named as the people known say, agents by their own names', () => {
  assert.deepEqual(membersOf(['user:ada', 'agent:scout', 'user:gone'], people), [
    { actor: 'user:ada', name: 'Ada', kind: 'person' },
    { actor: 'agent:scout', name: 'scout', kind: 'agent' },
    { actor: 'user:gone', name: 'Somebody', kind: 'person' },
  ]);
  assert.deepEqual(membersOf(undefined, people), []);
});

test('whoever may be added is found by part of their name, never one already in, those it begins with first', () => {
  assert.deepEqual(
    addableOf('', ['scout'], people, ['user:ada']).map((one) => one.who),
    ['user:grace', 'agent:scout'],
  );
  assert.deepEqual(
    addableOf('a', ['scout', 'atlas'], people, []).map((one) => one.name),
    ['Ada', 'atlas', 'Grace'],
  );
  assert.deepEqual(addableOf('zed', ['scout'], people, []), []);
});

test('who manages them holds what changing their secrets takes', () => {
  assert.equal(manages(['*']), true);
  assert.equal(manages(['environments:secrets']), true);
  assert.equal(manages(['projects', 'secrets:use']), false);
});

test('what members come to is said in a sentence', () => {
  assert.match(pageSaid([]), /^Open: whoever may read the project/);
  assert.match(pageSaid(['user:ada']), /^Kept to one member/);
  assert.match(oneSaid('prod', ['user:ada', 'agent:scout']), /^Kept to 2 members .* run it\.$/);
  assert.match(oneSaid('prod', undefined), /sees prod/);
});

test('the standard things are everyone in the project\'s until members are named, and secrets and changes are given apart', () => {
  assert.equal(standardSaid([]).who, 'Everyone in the project');
  assert.equal(standardSaid(undefined).who, 'Everyone in the project');
  assert.equal(standardSaid(['user:ada']).who, 'Its members');
  assert.match(standardSaid([]).may, /variables and runs, and run one as its rules allow/);
  assert.doesNotMatch(standardSaid([]).may, /secret/i);
  assert.match(GRANULAR.may, /^Secrets and who the members are; adding or removing an environment/);
});
