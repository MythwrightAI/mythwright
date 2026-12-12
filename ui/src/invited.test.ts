import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addCalled, addedSaid, channelOf, mayAnswer, mayUnbring, mayWithdraw, registeringCalled, statusSaid, unbringSaid, unbroughtSaid, waySaid } from './invited.ts';
import type { Invitation, Registering } from './invited.ts';

const one = (status: Invitation['status']): Invitation => ({
  id: 'cinv_1', channel: 'ch_1', channel_name: 'Quince', kept: true, invitee: 'user:nell', name: 'Nell',
  by: 'user:mira', by_name: 'Mira', made: 0, expires: 1, status,
});
const writes = ['channels:read', 'channels:write'];

test('a person added is added, or invited where the channel asks first', () => {
  assert.equal(addCalled('Nell', undefined), 'Add Nell');
  assert.equal(addCalled('Nell', true), 'Invite Nell');
  assert.equal(addedSaid('Nell', '#orchard', false), 'Nell is now in #orchard');
  assert.match(addedSaid('Nell', '#orchard', true), /^Nell is invited to #orchard: they join once they accept/);
  assert.match(waySaid(false), /at once/);
  assert.match(waySaid(true), /joins once they accept/);
});

test('an invitation says what came of it to whoever reads it', () => {
  assert.equal(channelOf(one('waiting')), 'Quince');
  assert.equal(channelOf({ kept: false, channel_name: 'orchard' }), '#orchard');
  assert.equal(statusSaid(one('waiting'), 'user:nell'), 'Mira invited you to Quince. You join it once you accept.');
  assert.equal(statusSaid(one('waiting'), 'user:ola'), 'Nell is invited to Quince, and has not answered yet.');
  assert.equal(statusSaid(one('accepted'), 'user:nell'), 'You accepted, and are in Quince.');
  assert.match(statusSaid(one('expired'), 'user:nell'), /ran out a week after it was made: Mira may invite you again/);
});

test('accept and decline are offered its invitee while it waits, and Remove its maker and the managers', () => {
  assert.ok(mayAnswer(one('waiting'), { actor: 'user:nell', scopes: writes }));
  assert.ok(!mayAnswer(one('waiting'), { actor: 'user:ola', scopes: writes }));
  assert.ok(!mayAnswer(one('accepted'), { actor: 'user:nell', scopes: writes }));
  assert.ok(!mayAnswer(one('waiting'), { actor: 'user:nell', scopes: ['channels:read'] }));
  assert.ok(mayWithdraw(one('waiting'), { actor: 'user:mira', scopes: writes }, false));
  assert.ok(mayWithdraw(one('waiting'), { actor: 'user:ola', scopes: writes }, true));
  assert.ok(!mayWithdraw(one('waiting'), { actor: 'user:ola', scopes: writes }, false));
  assert.ok(!mayWithdraw(one('declined'), { actor: 'user:mira', scopes: writes }, false));
});

const registering = (more: Partial<Registering>): Registering => ({
  id: 'rinv_1', for_email: true, by: 'user:mira', by_name: 'Mira', made: 0, expires: 1, alone: true, ...more,
});

test('an invitation to register is listed by its email, or said without one where none is shown', () => {
  assert.equal(registeringCalled(registering({ email: 'nell@example.com' })), 'nell@example.com');
  assert.equal(registeringCalled(registering({})), 'Somebody invited by email');
  assert.equal(registeringCalled(registering({ for_email: false })), 'Whoever registers with its code');
});

test('remove takes the channel from an invitation to register, and withdraws one that names it alone', () => {
  const alone = registering({ email: 'nell@example.com' });
  const more = registering({ email: 'nell@example.com', alone: false });
  assert.equal(unbringSaid(alone, '#orchard'), 'Withdraw the invitation to register of nell@example.com, which names #orchard alone');
  assert.equal(unbringSaid(more, '#orchard'), 'Take #orchard from the invitation to register of nell@example.com');
  assert.equal(unbroughtSaid(alone, '#orchard', true), 'The invitation to register of nell@example.com is withdrawn');
  assert.equal(unbroughtSaid(more, '#orchard', false), 'Registering no longer brings nell@example.com into #orchard');
  assert.ok(mayUnbring(alone, { actor: 'user:mira', scopes: writes }, false));
  assert.ok(mayUnbring(alone, { actor: 'user:ola', scopes: writes }, true));
  assert.ok(!mayUnbring(alone, { actor: 'user:ola', scopes: writes }, false));
  assert.ok(!mayUnbring(alone, { actor: 'user:mira', scopes: ['channels:read'] }, true));
});

test('whoever made an invitation reads what came of it on the page of the line that told them', () => {
  assert.equal(statusSaid(one('declined'), 'user:mira'), 'Nell declined the invitation to Quince.');
  assert.equal(statusSaid(one('withdrawn'), 'user:mira'), 'The invitation to Quince was withdrawn.');
});
