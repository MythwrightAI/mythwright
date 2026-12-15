import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { goingLines, removing } from './removing.ts';

test('what removing a project takes is said a line a kind, and nothing of a kind there is none of', () => {
  const going = {
    running: [{ id: 'in_1', blueprint: 'std/fleet@37', key: 'fleet' }],
    agents: ['shop-worker-1', 'shop-architect-1'],
    channels: [{ id: 'ch_1', name: 'shop' }],
    tables: ['board'],
    cards: 1,
  };
  assert.deepEqual(goingLines(going), [
    '1 running process: std/fleet',
    '2 agents: shop-worker-1, shop-architect-1',
    '1 channel: #shop',
    '1 table: board',
    '1 card on its board',
  ]);
  assert.deepEqual(goingLines({ running: [], agents: [], channels: [], tables: [], cards: 0 }), []);
  const two = [{ id: 'in_1', blueprint: 'std/fleet@37', key: 'fleet' }, { id: 'in_2', blueprint: 'std/board@3', key: 'board' }];
  assert.equal(goingLines({ running: two, agents: [], channels: [], tables: [], cards: 2 })[0], '2 running processes: std/fleet, std/board');
  assert.equal(removing('a b'), '/projects/a%20b/remove');
});
