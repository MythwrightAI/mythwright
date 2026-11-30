import assert from 'node:assert/strict';
import { test } from 'node:test';
import { choseIn, editAll, heldOf, openOf, opened, pressOf } from './topicediting.ts';
import type { Press } from './topicediting.ts';

test('nothing is open to be written until it is opened', () => {
  assert.deepEqual(openOf({}, 'body'), { open: false, focus: undefined, at: null });
  assert.deepEqual(openOf({}, 'summary'), { open: false, focus: undefined, at: null });
});

test('a document opened by a press takes the cursor once, each press anew', () => {
  const once = opened({}, 'summary', true);
  assert.deepEqual(openOf(once, 'summary'), { open: true, focus: 1, at: null });
  assert.equal(openOf(once, 'body').focus, undefined, 'the other is not given the cursor');
  const twice = opened(opened(once, 'summary', false), 'summary', true);
  assert.equal(openOf(twice, 'summary').focus, 2, 'opened again, it is asked for anew');
});

test('a document left is closed, and the article left forgets the heading it was opened at', () => {
  const at = opened({}, 'body', true, 'rolling-back');
  assert.equal(openOf(at, 'body').at, 'rolling-back');
  const left = opened(at, 'body', false);
  assert.deepEqual(openOf(left, 'body'), { open: false, focus: 1, at: null });
  assert.equal(openOf(opened(at, 'summary', true), 'body').at, 'rolling-back', 'the summary opened leaves the article where it was');
});

test('Edit at the head opens the article and its summary where it has one; at a heading, the article alone', () => {
  const all = editAll({}, null, true);
  assert.equal(openOf(all, 'body').open && openOf(all, 'summary').open, true);
  assert.equal(openOf(all, 'body').focus, 1, 'the cursor in the article');
  assert.equal(openOf(editAll({}, null, false), 'summary').open, false, 'a summary that is not there is not opened');
  const at = editAll({}, 'Steps', true);
  assert.deepEqual(openOf(at, 'body'), { open: true, focus: 1, at: 'Steps' });
  assert.equal(openOf(at, 'summary').open, false);
  assert.equal(openOf(editAll({ summary: true }, 'Steps', true), 'summary').open, true, 'one open already stays open');
});

test('the head says Editing while any document may be left, and asks before leaving only where something is unsaved', () => {
  assert.deepEqual(heldOf({}), { editing: false, unsaved: false });
  assert.deepEqual(heldOf({ body: { leavable: false, unsaved: false } }), { editing: false, unsaved: false }, 'an empty article open anyway is not being written');
  assert.deepEqual(heldOf({ body: { leavable: true, unsaved: false } }), { editing: true, unsaved: false });
  assert.deepEqual(heldOf({ body: { leavable: true, unsaved: false }, summary: { leavable: true, unsaved: true } }), { editing: true, unsaved: true }, 'the summary typed in counts');
});

const press = (key: string, more: Partial<Press> = {}): Press => ({ key, ctrl: false, meta: false, alt: false, shift: false, used: false, where: 'doc', over: false, drawer: false, ...more });

test('Escape leaves editing only where nothing else used it or would have', () => {
  assert.equal(pressOf(press('Escape'), true), 'leave');
  assert.equal(pressOf(press('Escape', { where: 'page' }), true), 'leave', 'with nothing holding the keyboard');
  assert.equal(pressOf(press('Escape'), false), null, 'nothing is being written');
  assert.equal(pressOf(press('Escape', { used: true }), true), null, 'a picker in the editor put itself away');
  assert.equal(pressOf(press('Escape', { over: true }), true), null, 'a dialog or a menu was open');
  assert.equal(pressOf(press('Escape', { drawer: true }), true), null, 'the drawer goes first');
  assert.equal(pressOf(press('Escape', { where: 'field' }), true), null, 'in the title');
  assert.equal(pressOf(press('Escape', { where: 'away' }), true), null, 'outside the page');
  assert.equal(pressOf(press('Escape', { shift: true }), true), null);
});

test('Ctrl or Cmd and S saves and stays, and keeps the browser from saving the page', () => {
  assert.equal(pressOf(press('s', { ctrl: true }), true), 'save');
  assert.equal(pressOf(press('s', { meta: true, where: 'field' }), true), 'save', 'from the title too');
  assert.equal(pressOf(press('S', { ctrl: true, where: 'page' }), true), 'save', 'with Caps Lock on');
  assert.equal(pressOf(press('s', { ctrl: true, used: true }), true), null, 'the editor saved already');
  assert.equal(pressOf(press('s', { ctrl: true, over: true }), true), 'hold', 'under a dialog nothing is saved, nor the page');
  assert.equal(pressOf(press('s', { ctrl: true, where: 'away' }), true), null);
  assert.equal(pressOf(press('s', { ctrl: true, shift: true }), true), null);
  assert.equal(pressOf(press('s', { ctrl: true }), false), null, 'nothing is being written: the browser has it');
  assert.equal(pressOf(press('s'), true), null);
});

test('words chosen as a document was read open it with them, to it alone, and a press after forgets them', () => {
  const chosen = { anchor: { quote: 'tag' }, act: { tool: 'bold' as const } };
  const at = choseIn({}, 'summary', chosen);
  assert.deepEqual(openOf(at, 'summary'), { open: true, focus: 1, at: null, chosen });
  assert.equal(openOf(at, 'body').open, false, 'the other stays as it was');
  assert.equal(openOf(at, 'body').chosen, undefined);
  assert.equal(openOf(editAll(at, null, true), 'body').chosen, undefined, 'Edit at the head forgets them');
  assert.equal(openOf(opened(at, 'summary', false), 'summary').chosen, undefined, 'and so does leaving');
});
