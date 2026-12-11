import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Attachment, Message } from './api.ts';
import { attachingSaid, mayUnattach, putBack, removedSaid, takenOff, unattachedSaid } from './unattached.ts';

const channel = { members: [{ actor: 'user:mira', manages: true }, { actor: 'user:theo' }, { actor: 'agent:worker' }] };
const writes = ['channels', 'projects'];

test('something is taken off a message by whoever said it or manages its channel, who may write there, and never in an archived one', () => {
  const theirs = { author: 'user:theo' };
  assert.equal(mayUnattach(channel, theirs, { actor: 'user:theo', scopes: writes }), true, 'whoever said it');
  assert.equal(mayUnattach(channel, theirs, { actor: 'user:mira', scopes: writes }), true, 'whoever manages the channel');
  assert.equal(mayUnattach(channel, { author: 'agent:worker' }, { actor: 'user:theo', scopes: writes }), false, 'another member, of somebody else\'s message');
  assert.equal(mayUnattach(channel, theirs, { actor: 'user:theo', scopes: ['channels:read'] }), false, 'reading the channel is not writing there');
  assert.equal(mayUnattach({ ...channel, archived: { at: 1 } }, theirs, { actor: 'user:theo', scopes: writes }), false, 'nothing is changed in an archived channel');
  assert.equal(mayUnattach(undefined, theirs, { actor: 'user:theo', scopes: writes }), false);
  assert.equal(mayUnattach(channel, theirs, null), false);
});

const copy: Attachment = { id: 'att_1', name: 'shot.png', media: 'image/png', size: 10 };
const file: Attachment = { id: 'att_2', name: 'notes.md', media: 'text/markdown', size: 0, file: { project: 'shop', path: 'docs/notes.md' } };
const said: Message = { id: 'msg_1', channel: 'ch_1', author: 'user:theo', author_name: 'Theo', body: 'look', reply_to: null, attachments: [copy, file], created: 1 };
const removed = { id: 'att_2', name: 'notes.md', by: 'user:mira', by_name: 'Mira', at: 5 };

test('a message something was taken off carries it no longer and says what was taken off and by whom; given back it carries it again', () => {
  const off = takenOff(said, 'att_2', removed);
  assert.deepEqual(off.attachments, [copy]);
  assert.deepEqual(off.removed, [removed]);
  assert.equal(takenOff(said, 'att_9', removed), said, 'one it does not carry leaves it as it was');
  assert.equal(removedSaid(removed), 'notes.md was removed from this message by Mira');
  const back = putBack(off, file);
  assert.deepEqual(back.attachments, [copy, file]);
  assert.deepEqual(back.removed, []);
  assert.equal(putBack(said, file), said, 'one it carries already is not carried twice');
  assert.equal(unattachedSaid({ name: 'notes.md', file: file.file! }), 'notes.md was removed from this message; the file stays in shop.');
});

test('moving a file to the Trash says first which messages attach it, and nothing where none does', () => {
  const one = { attachment: 'att_2', message: 'msg_1', channel: 'ch_1', called: '#shop', author_name: 'Theo', created: 1, path: 'docs/notes.md' };
  assert.equal(attachingSaid([], 0), null);
  assert.equal(attachingSaid([one], 0), 'It is attached to a message in #shop. Each will say it is in the Trash until it is given back.');
  assert.equal(attachingSaid([one, { ...one, message: 'msg_2' }], 1), 'It is attached to 3 messages in #shop, and 1 you may not read. Each will say it is in the Trash until it is given back.');
  assert.equal(attachingSaid([], 2), 'It is attached to 2 messages. Each will say it is in the Trash until it is given back.');
});
