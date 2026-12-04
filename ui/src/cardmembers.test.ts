import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addable, choicesOf, chosenOf, kindSaid, marksSaid, roleCalled, spendSaid } from './cardmembers.ts';
import type { OnCard } from './cardmembers.ts';

const agent = (more: Partial<OnCard> = {}): OnCard => ({
  actor: 'agent:helper',
  name: 'helper',
  kind: 'agent',
  marks: ['member'],
  own: { role: null, follows: null, may: null, model: null, turns: null, cost: null, notify: null },
  applies: {
    role: { value: null, from: null },
    follows: { value: true, from: 'board' },
    may: { value: 'change', from: 'own', holds: true },
    model: { value: 'quick', from: 'own' },
    spend: { turns: null, cost: null, had: 0, spent: 0, stopped: null },
  },
  models: [
    { id: 'quick', label: 'Quick' },
    { id: 'deep', label: 'Deep' },
  ],
  ...more,
});

test('what counts somebody on a card is said in words, in one order whatever order it came in', () => {
  assert.deepEqual(marksSaid(['member', 'commented', 'assignee', 'following']), ['Assignee', 'Following', 'Commented', 'Added']);
  assert.equal(kindSaid(agent({ marks: ['reviewer', 'member'] }), null), 'agent · Reviewer · Added');
  const person: OnCard = { ...agent(), actor: 'user:1', name: 'Ada', kind: 'person', marks: ['commented'] };
  assert.equal(kindSaid(person, 'user:1'), 'human · you · Commented');
  // The factory's bot, on a card it moved and gave to somebody, is said as a bot with what it did.
  const bot: OnCard = { ...person, actor: 'bot:conductor', name: 'conductor', kind: 'bot', marks: ['moved', 'assigned'] };
  assert.equal(kindSaid(bot, 'user:1'), 'bot · Moved it · Gave it to somebody');
  // A project's conductor, the factory's bot in the card's project, by its own word and never as a person.
  const conductor: OnCard = { ...bot, actor: 'conductor:shop', name: 'Shop conductor', kind: 'conductor', marks: ['moved'] };
  assert.equal(kindSaid(conductor, 'user:1'), 'conductor · Moved it');
});

test('each setting is offered with what applies where it is left unsaid first, and never more than an agent holds', () => {
  assert.deepEqual(
    choicesOf('follows', agent()).map((one) => one.label),
    ['Answers without being named, as the board says', 'Answers without being named', 'Only when named'],
  );
  const watching = agent({ applies: { ...agent().applies, follows: { value: true, from: 'role' } } });
  assert.equal(choicesOf('follows', watching)[0]!.label, 'Answers without being named, as its role here says');
  assert.deepEqual(choicesOf('may', agent()).map((one) => one.value), ['', 'read', 'change']);
  const reads = agent({ applies: { ...agent().applies, may: { value: 'read', from: 'own', holds: false } } });
  assert.deepEqual(choicesOf('may', reads).map((one) => one.value), ['', 'read'], 'it cannot be let do what it does not hold');
  assert.deepEqual(choicesOf('model', agent()).map((one) => one.label), ['Its own: quick', 'Quick', 'Deep']);
  assert.deepEqual(choicesOf('role', agent()).map((one) => one.label), ['No role of its own', 'Worker', 'Reviewer', 'Watcher', 'Answers when asked']);
});

test('what is chosen is what the card says, its assignee being its worker', () => {
  assert.equal(chosenOf('follows', agent()), '');
  assert.equal(chosenOf('follows', agent({ own: { ...agent().own, follows: false } })), 'off');
  assert.equal(chosenOf('turns', agent({ own: { ...agent().own, turns: 3 } })), '3');
  assert.equal(chosenOf('role', agent({ applies: { ...agent().applies, role: { value: 'worker', from: 'assignee' } } })), 'worker');
  assert.equal(roleCalled('asked'), 'Answers when asked');
  assert.equal(roleCalled(null), 'None');
});

test('a spend limit says what it allows and what was spent against it', () => {
  assert.equal(spendSaid(agent()), 'No limit here; 0 turns so far');
  const limited = agent({ applies: { ...agent().applies, spend: { turns: 1, cost: 2, had: 1, spent: 0.5, stopped: 'stops' } } });
  assert.equal(spendSaid(limited), 'At most 1 turn or $2.00 here; 1 turn, $0.50 so far');
});

test('whoever can be added is everybody not brought onto the card already, those whose names begin so first', () => {
  const people = [{ actor: 'user:2', name: 'Helga' }, { actor: 'user:3', name: 'Otto' }];
  const on = [agent()];
  assert.deepEqual(addable('hel', ['helper', 'shelf'], people, on).map((one) => one.who), ['user:2', 'shelf']);
  assert.deepEqual(addable('', ['helper'], people, []).map((one) => one.name), ['Helga', 'helper', 'Otto']);
});
