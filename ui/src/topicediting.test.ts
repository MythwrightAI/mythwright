import assert from 'node:assert/strict';
import { test } from 'node:test';
import { focusIn, openOf, pressOf } from './topicediting.ts';
import type { Press } from './topicediting.ts';

test('the cursor is asked into a document once for each press, and the other is asked nothing', () => {
  assert.deepEqual(openOf({}, 'body'), { focus: undefined });
  const once = focusIn({}, 'summary');
  assert.deepEqual(openOf(once, 'summary'), { focus: 1 });
  assert.equal(openOf(once, 'body').focus, undefined);
  assert.equal(openOf(focusIn(once, 'summary'), 'summary').focus, 2, 'asked again, it is asked anew');
  assert.deepEqual(openOf(focusIn(once, 'body'), 'body'), { focus: 2 });
});

const press = (key: string, more: Partial<Press> = {}): Press => ({ key, ctrl: false, meta: false, alt: false, shift: false, used: false, where: 'doc', over: false, ...more });

test('Ctrl or Cmd and S saves at once, and keeps the browser from saving the page', () => {
  assert.equal(pressOf(press('s', { ctrl: true }), true), 'save');
  assert.equal(pressOf(press('s', { meta: true, where: 'field' }), true), 'save', 'from the title too');
  assert.equal(pressOf(press('S', { ctrl: true, where: 'page' }), true), 'save', 'with Caps Lock on');
  assert.equal(pressOf(press('s', { ctrl: true, used: true }), true), null, 'the editor saved already');
  assert.equal(pressOf(press('s', { ctrl: true, over: true }), true), 'hold', 'under a dialog nothing is saved, nor the page');
  assert.equal(pressOf(press('s', { ctrl: true, where: 'away' }), true), null);
  assert.equal(pressOf(press('s', { ctrl: true, shift: true }), true), null);
  assert.equal(pressOf(press('s', { ctrl: true }), false), null, 'whoever only reads: the browser has it');
  assert.equal(pressOf(press('Escape'), true), null, 'Escape leaves nothing: there is no editing to leave');
});
