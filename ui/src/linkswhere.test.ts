import assert from 'node:assert/strict';
import { test } from 'node:test';
import { whereOpened } from './linkswhere.ts';

test('a link opens where the reader said, the other way with Ctrl or Cmd, and in the browser where the drawer cannot read it', () => {
  assert.equal(whereOpened('drawer', false, true), 'drawer');
  assert.equal(whereOpened('drawer', true, true), 'browser');
  assert.equal(whereOpened('browser', false, true), 'browser');
  assert.equal(whereOpened('browser', true, true), 'drawer');
  // A setting kept before it was a word is as usual: the drawer.
  assert.equal(whereOpened('', false, true), 'drawer');
  // The factory fetches nothing, or the link is no page's: the browser, whichever way.
  assert.equal(whereOpened('drawer', false, false), 'browser');
  assert.equal(whereOpened('browser', true, false), 'browser');
});
