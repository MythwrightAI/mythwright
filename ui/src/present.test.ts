import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hereWords, marksOf, presentOn, talkersIn } from './present.ts';

const line = (topic: string, actor: string | null, who: string) => ({ topic, actor, who });

test('who said something on a card is read from its history, each once, in the order they first did', () => {
  const lines = [
    line('board.item.created', 'user:1', 'Adam'),
    line('record.commented', 'user:1', 'Adam'),
    line('record.commented', 'agent:shop-architect', 'shop-architect'),
    line('board.item.moved', 'agent:shop-worker-1', 'shop-worker-1'),
    line('record.commented', 'user:1', 'Adam'),
    line('board.item.commented', 'user:2', 'Bea'),
    line('record.commented', null, 'someone'),
  ];
  assert.deepEqual(talkersIn(lines), [
    { actor: 'user:1', who: 'Adam' },
    { actor: 'agent:shop-architect', who: 'shop-architect' },
    { actor: 'user:2', who: 'Bea' },
  ]);
});

test('everyone who said something, every agent following and every agent answering now are here, each once and marked as each', () => {
  const said = [
    { actor: 'agent:shop-architect', who: 'shop-architect' },
    { actor: 'user:1', who: 'Adam' },
  ];
  const here = presentOn(said, ['shop-architect', 'shop-reviewer-1'], ['shop-architect']);
  // People first, then agents, each in the order they came.
  assert.deepEqual(
    here.map((one) => [one.name, marksOf(one)]),
    [
      ['Adam', 'said something'],
      ['shop-architect', 'said something · follows · answering now'],
      ['shop-reviewer-1', 'follows'],
    ],
  );
  assert.equal(hereWords(here.length), '3 members are here');
  assert.equal(hereWords(1), '1 member is here');
  assert.deepEqual(presentOn([], [], []), []);
});

test('somebody is called by the name the page knows them by now, else the one they said something under', () => {
  const here = presentOn([{ actor: 'user:1', who: 'Unnamed' }], [], [], (actor) => (actor === 'user:1' ? 'Adam' : null));
  assert.equal(here[0]!.name, 'Adam');
});
