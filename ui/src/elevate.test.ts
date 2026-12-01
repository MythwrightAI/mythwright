import assert from 'node:assert/strict';
import { test } from 'node:test';
import { elevatedScope, endedSaid, heldOnce, indicated, lasts, minutesLeft, provedSaid } from './elevate.ts';

test('a scope of the elevated area is held only while elevated, and no other is', () => {
  assert.equal(elevatedScope('elevated'), true);
  assert.equal(elevatedScope('elevated:erase'), true);
  assert.equal(elevatedScope('admin'), false);
  assert.equal(elevatedScope('private:elevated'), false);
});

test('what is offered is what is held now and what is held once elevated', () => {
  assert.deepEqual(heldOnce({ scopes: ['admin'], held_back: ['elevated'] }), ['admin', 'elevated']);
  assert.deepEqual(heldOnce({ scopes: ['board'] }), ['board']);
  assert.deepEqual(heldOnce(null), []);
});

test('an elevation lasts until its time and not at it', () => {
  const elevation = { id: 'elev_1', until: 600_000, proved: 'password' };
  assert.equal(lasts(elevation, 599_999), true);
  assert.equal(lasts(elevation, 600_000), false);
  assert.equal(lasts(null, 0), false);
});

test('the indicator counts whole minutes, a minute begun counted whole, and under one says so', () => {
  assert.equal(minutesLeft(600_000, 0), 10);
  assert.equal(minutesLeft(600_000, 150_000), 8);
  assert.equal(indicated(600_000, 150_000), 'Elevated · 8 min');
  assert.equal(indicated(600_000, 560_000), 'Elevated · <1 min');
  assert.equal(minutesLeft(600_000, 700_000), 0);
});

test('how one was proved and how it ended are said in words', () => {
  assert.equal(provedSaid('data folder'), 'terminal on this machine');
  assert.equal(provedSaid('password'), 'password');
  assert.equal(endedSaid('expired'), 'ran out');
  assert.equal(endedSaid(null), '');
});
