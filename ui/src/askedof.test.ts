import assert from 'node:assert/strict';
import { test } from 'node:test';
import { askWords, whoToAsk } from './askedof.ts';

const agents = [
  { name: 'learn-worker-1', project: 'learn', role: 'worker' },
  { name: 'learn-tutor-1', project: 'learn', role: 'tutor' },
  { name: 'shop-worker-1', project: 'shop', role: 'worker' },
  { name: 'helper', project: null, role: 'tutor' },
];

test('Ask names the agent asked last, else the project’s tutor, else a tutor of no project, else its first agent', () => {
  const cases: [string | null, string | null, string | null][] = [
    ['learn', null, 'learn-tutor-1'],
    ['learn', 'shop-worker-1', 'shop-worker-1'],
    ['learn', 'gone-agent', 'learn-tutor-1'],
    ['shop', null, 'helper'],
    ['nowhere', null, 'helper'],
    [null, null, 'helper'],
  ];
  for (const [project, last, named] of cases) assert.equal(whoToAsk(agents, project, last), named, `${project} ${last}`);
  assert.equal(whoToAsk(agents.slice(0, 3), 'shop', null), 'shop-worker-1');
  assert.equal(whoToAsk([], 'shop', null), null);
});

test('the comment that asks begins with the agent named, or with @ to name one', () => {
  assert.equal(askWords('learn-tutor-1'), '@learn-tutor-1 ');
  assert.equal(askWords(null), '@');
});
