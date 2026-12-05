import assert from 'node:assert/strict';
import { test } from 'node:test';

import { readAs } from './readfield.ts';

const text = { kind: 'text' };

test('a value is read by what it is: nothing as empty, a tick either way, an address, and words over a line', () => {
  assert.equal(readAs(text, null), 'empty');
  assert.equal(readAs(text, ''), 'empty');
  assert.equal(readAs({ kind: 'list' }, []), 'empty');
  assert.equal(readAs({ kind: 'flag' }, null), 'flag', 'a tick not given is a no, never empty');
  assert.equal(readAs(text, 'https://example.com/runs/4'), 'address');
  assert.equal(readAs(text, 'see https://example.com/runs/4'), null, 'an address among words is words');
  assert.equal(readAs(text, 'one\ntwo'), 'long');
  assert.equal(readAs(text, 'x'.repeat(81)), 'long');
  assert.equal(readAs({ kind: 'document' }, 'short'), 'long', 'a document is read as text however short');
});

test('anything else is drawn as its cell draws it', () => {
  assert.equal(readAs(text, 'cargo xtask check'), null);
  assert.equal(readAs({ kind: 'choice' }, 'passed'), null);
  assert.equal(readAs({ kind: 'number' }, 201), null);
  assert.equal(readAs({ kind: 'choice' }, 'x'.repeat(90)), null, 'a choice is its chip however long');
});
