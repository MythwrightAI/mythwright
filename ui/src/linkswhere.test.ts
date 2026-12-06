import assert from 'node:assert/strict';
import { test } from 'node:test';
import { whereOpened } from './linkswhere.ts';

test('a link offers both ways at the pointer, opens where the reader said, and in a browser tab with Ctrl or Cmd', () => {
  assert.equal(whereOpened('ask', false, true), 'ask');
  assert.equal(whereOpened('ask', true, true), 'browser');
  // A setting kept before it was a word, or a word it no longer has, is as usual: both offered.
  assert.equal(whereOpened('', false, true), 'ask');
  assert.equal(whereOpened('drawer', false, true), 'ask');
  assert.equal(whereOpened('beside', false, true), 'beside');
  assert.equal(whereOpened('beside', true, true), 'browser');
  assert.equal(whereOpened('browser', false, true), 'browser');
  assert.equal(whereOpened('browser', true, true), 'beside');
  // The factory fetches nothing, or the link is no page's: the browser, whichever way.
  assert.equal(whereOpened('ask', false, false), 'browser');
  assert.equal(whereOpened('beside', false, false), 'browser');
  assert.equal(whereOpened('browser', true, false), 'browser');
});
