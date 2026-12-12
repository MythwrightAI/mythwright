import assert from 'node:assert/strict';
import { test } from 'node:test';
import { plainOf } from './profilevars.ts';

test("a profile variable typed in the client is a number, true or false where it reads as one, and text otherwise", () => {
  assert.equal(plainOf('4'), 4);
  assert.equal(plainOf(' 2.5 '), 2.5);
  assert.equal(plainOf('true'), true);
  assert.equal(plainOf('false'), false);
  assert.equal(plainOf('https://api.example'), 'https://api.example');
  assert.equal(plainOf('  '), '  ');
});
