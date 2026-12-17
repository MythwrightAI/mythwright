import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { madeSaid, maker } from './projectmade.ts';

test('who made a project is said as whoever reads would say it', () => {
  assert.equal(maker('user:ada', 'user:ada'), 'you');
  assert.equal(maker('user:ada', 'user:grace'), 'somebody else');
  assert.equal(maker('agent:shop-worker-1', null), 'shop-worker-1');
  assert.equal(maker('key:key_1', null), 'a key (key_1)');
  assert.equal(maker('conductor:@', null), 'conductor:@');
});

test('a project says who made it, through which door and when, and nothing where that was not kept', () => {
  const made = { made_by: 'key:key_1', made_through: 'the API' };
  assert.equal(madeSaid(made, null, '2 hours ago'), 'Made by a key (key_1), through the API, 2 hours ago');
  assert.equal(madeSaid({ made_by: 'user:ada' }, 'user:ada', 'yesterday'), 'Made by you, yesterday');
  assert.equal(madeSaid({}, null, 'yesterday'), null);
  assert.equal(madeSaid({ made_by: '' }, null, 'yesterday'), null);
});
