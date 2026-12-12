import assert from 'node:assert/strict';
import { test } from 'node:test';
import { seatChannelIds, seatChannelsOf } from './seatchannels.ts';

test("a blind council's seat channels are found under the council of the channel it is a member of (card 1334)", () => {
  const shop = { id: 'c1', name: 'shop', project: 'shop', members: [{ actor: 'user:u1' }, { actor: 'council:review' }] };
  const kept = (id: string, title: string, project = 'shop', more = {}) => ({ id, name: id, project, kept: true, title, members: [{ actor: 'user:u1' }], ...more });
  const all = [
    shop,
    kept('k2', '@review in #shop · bo'),
    kept('k1', '@review in #shop · ann'),
    kept('k3', '@review in #shop · cy', 'yard'),
    kept('k4', '@design in #shop · ann'),
    kept('k5', '@review in #shop · '),
    kept('k6', 'Pay review'),
    kept('k7', '@review in #shop · dan', 'shop', { archived: { at: 1 } }),
    { id: 'c2', name: '@review in #shop · eve', project: 'shop', members: [] },
  ];
  assert.deepEqual(
    seatChannelsOf(all, shop, 'review').map((one) => [one.agent, one.channel.id]),
    [
      ['ann', 'k1'],
      ['bo', 'k2'],
    ],
  );
  // Only those of a council the channel has: @design is no member of #shop, so its channel stays where it is.
  assert.deepEqual([...seatChannelIds(all)].sort(), ['k1', 'k2']);
});
