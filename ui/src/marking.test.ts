import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lineOf, pinnedCalled, savedCalled, savedIdOf, savedIdOfLine, whereSaved } from './marking.ts';
import type { SavedLine } from './marking.ts';
import { messageStep } from './messagekeys.ts';
import { NOTHING_ARRANGED } from './arranged.ts';
import { everyoneId, hiddenPins, isMessagePin, messageKey, messageTab, panelTabs, PINNED_MESSAGES, pinKey, pinnable, withUnseen } from './pinned.ts';
import type { Pinned, PublicPin } from './pinned.ts';

const pin = (tab: Pinned): PublicPin => ({ key: pinKey(tab), tab, by: 'user:ada', by_name: 'Ada', added: 1 });

test('a message a channel pins is known by its key, and is no tab of the workbench to pin', () => {
  assert.equal(pinKey(messageTab('msg_1')), 'message:msg_1');
  assert.equal(messageKey('msg_1'), 'message:msg_1');
  assert.ok(isMessagePin(pin(messageTab('msg_1'))));
  assert.ok(!isMessagePin(pin({ kind: 'activity' })));
  assert.equal(pinnable({ kind: 'activity' }), true);
  assert.equal(pinnable(messageTab('msg_1')), false);
});

test("the messages a channel pins are one tab of its panel, its Pinned, first of the channel's, and hidden by nobody", () => {
  const board: Pinned = { kind: 'board', project: 'shop' };
  const pins = [pin(board), pin(messageTab('msg_1')), pin(messageTab('msg_2'))];
  const tabs = panelTabs(['media', 'channel'], pins, NOTHING_ARRANGED, 'c1');
  assert.deepEqual(tabs.map((one) => one.id), ['media', 'channel', PINNED_MESSAGES, everyoneId('board:shop')]);
  const pinned = tabs.find((one) => one.id === PINNED_MESSAGES);
  assert.deepEqual(pinned?.kind === 'messages' ? pinned.pins.map((one) => one.key) : null, ['message:msg_1', 'message:msg_2']);
  // A message pinned is never among the pins hidden, nor brought back from the +.
  const hid = withUnseen(NOTHING_ARRANGED, 'c1', board, true);
  assert.deepEqual(hiddenPins(pins, hid, 'c1').map((one) => one.key), ['board:shop']);
  // With none pinned there is no Pinned.
  assert.deepEqual(panelTabs(['media'], [pin(board)], NOTHING_ARRANGED, 'c1').map((one) => one.id), ['media', everyoneId('board:shop')]);
});

test('the keyboard goes from message to message and stops at either end', () => {
  assert.equal(messageStep(3, 2, 'down'), null, 'the newest stays where it is');
  assert.equal(messageStep(3, 2, 'up'), 1);
  assert.equal(messageStep(3, 0, 'up'), null);
  assert.equal(messageStep(3, 1, 'top'), 0);
  assert.equal(messageStep(3, 0, 'end'), 2);
  assert.equal(messageStep(3, -1, 'down'), 0);
  assert.equal(messageStep(0, -1, 'down'), null);
});

test('what leads to what is marked says how many, and a line says where and what', () => {
  assert.equal(savedCalled(0), 'Saved: nothing yet');
  assert.equal(savedCalled(1), 'Saved: 1 item');
  assert.equal(savedCalled(3), 'Saved: 3 items');
  assert.equal(pinnedCalled(1), 'Pinned: 1 message');
  assert.equal(pinnedCalled(2), 'Pinned: 2 messages');
  assert.equal(whereSaved({ channel_name: 'general' }), '#general');
  assert.equal(whereSaved({ channel_name: 'ch_1', channel_title: 'Board minutes' }), 'Board minutes');
  assert.equal(lineOf({ body: 'the till\n\n is short ' }), 'the till is short');
  assert.equal(lineOf({ body: '', attachments: [{ name: 'a.png' } as never, { name: 'b.pdf' } as never] }), 'a.png, b.pdf');
});

test('a line of the inbox is saved by its message where it is of something said, and by its own id otherwise', () => {
  const line = { id: 'inb_1', about: 'msg_1', said_by: 'msg_2' };
  assert.equal(savedIdOfLine({ ...line, kind: 'named' }), 'msg_1');
  assert.equal(savedIdOfLine({ ...line, kind: 'message' }), 'msg_2');
  assert.equal(savedIdOfLine({ ...line, kind: 'message', said_by: undefined }), 'inb_1');
  for (const kind of ['told', 'commented', 'followed', 'following', 'notice'] as const) assert.equal(savedIdOfLine({ ...line, kind }), 'inb_1');
  // One of the list is known by the id it was saved by, a message's or a line's.
  assert.equal(savedIdOf({ line: { id: 'inb_1' }, added: 1 } as SavedLine), 'inb_1');
  assert.equal(savedIdOf({ message: { id: 'msg_1' }, added: 1, channel_name: 'general' } as SavedLine), 'msg_1');
});
