import assert from 'node:assert/strict';
import { test } from 'node:test';
import { takeDecidedSaid, takeHead, takeOffered, takeRunsAs, takeStanding } from './takeasked.ts';
import type { Take } from './takeasked.ts';
import { partsOf } from './reviewed.ts';

function take(over: Partial<Take> = {}): Take {
  return {
    ask: 'ask_1',
    kind: 'take',
    project: 'shop',
    blueprint: 'tally',
    version: '2',
    finds: '2',
    instances: [
      { id: 'in_1', key: 'recount', was: '1' },
      { id: 'in_2', key: 'tally', was: '1' },
    ],
    needs: ['blueprints:run', 'emit'],
    applier: { actor: 'user:ada', name: 'Ada' },
    asker: { actor: 'agent:helper', name: 'helper' },
    status: 'waiting',
    decided: null,
    at: 0,
    may: true,
    ...over,
  };
}

test('a take an agent asked for is a part the page draws', () => {
  const read = { parts: [{ kind: 'take', project: 'shop', take: take() }, { kind: 'pictures' }] };
  assert.deepEqual(
    partsOf(read).map((part) => part.kind),
    ['take'],
  );
});

test('the part says who asks to move what onto which version, whom it runs as and what the version may use', () => {
  assert.equal(takeHead(take()), 'helper asks to move 2 instances (recount, tally) of tally onto version 2');
  assert.equal(takeHead(take({ instances: [{ id: 'in_2', key: 'tally', was: '1' }] })), 'helper asks to move tally of tally onto version 2');
  assert.equal(takeRunsAs(take()), 'It runs as Ada before and after, and may use blueprints:run, emit.');
  assert.equal(takeRunsAs(take({ needs: [] })), 'It runs as Ada before and after.');
});

test('how it stands is said for each way it can stand', () => {
  const decided = { by: 'user:ada', name: 'Ada', at: 1, why: '' };
  assert.equal(takeStanding(take()), 'It waits for Ada to approve it, and nothing moves until then.');
  assert.equal(takeStanding(take({ status: 'approved', decided })), 'Ada approved it: it takes version 2 and runs as Ada still.');
  assert.equal(
    takeStanding(take({ status: 'approved', decided: { ...decided, took: [{ key: 'tally' }, { key: 'recount', failed: 'it no longer runs' }] } })),
    'Ada approved it: it takes version 2 and runs as Ada still. Not taken: recount (it no longer runs).',
  );
  assert.equal(takeStanding(take({ status: 'declined', decided: { ...decided, why: ' not yet ' } })), 'Ada declined it: not yet, and nothing moved.');
  assert.equal(takeStanding(take({ status: 'stale' })), 'tally finds another version since, so this take is not made.');
  assert.equal(takeStanding(take({ status: 'expired' })), 'Nobody decided it in the time it waits, and nothing moved.');
  assert.equal(takeStanding(take({ status: 'withdrawn' })), 'It was withdrawn, and nothing moved.');
});

test('approve and decline are offered while it waits to whoever the daemon says may, and otherwise why not', () => {
  assert.deepEqual(takeOffered(take()), { decide: true, why: null });
  assert.deepEqual(takeOffered(take({ may: false, why_not: 'you asked for this take' })), { decide: false, why: 'you asked for this take' });
  assert.deepEqual(takeOffered(take({ status: 'approved' })), { decide: false, why: null });
  assert.equal(takeDecidedSaid(take({ status: 'approved' })), 'Approved: 2 instances (recount, tally) of tally take version 2.');
  assert.equal(takeDecidedSaid(take({ status: 'declined' })), 'Declined: nothing of tally moves.');
  assert.equal(takeDecidedSaid(take()), null);
});
