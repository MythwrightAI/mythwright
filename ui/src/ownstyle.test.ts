import assert from 'node:assert/strict';
import { test } from 'node:test';
import { leftOut, styledOf, wornVersion } from './ownstyle.ts';
import type { Styled } from './ownstyle.ts';

const stands: Styled = { path: 'styles/custom.css', project: 'app', there: true, on: true, version: 'ab12' };

test('an address leaves the sheet out of its window where it says nocss, with or without a value', () => {
  const cases: [string, boolean][] = [
    ['?nocss', true],
    ['?nocss=1', true],
    ['?tab=board&nocss', true],
    ['', false],
    ['?css', false],
    ['?nocsss', false],
  ];
  for (const [search, wanted] of cases) assert.equal(leftOut(search), wanted, search);
});

test('a page wears the version said, and none where the sheet is not there, is off, or is left out of its window', () => {
  const cases: [Styled | null, boolean, string | null][] = [
    [stands, false, 'ab12'],
    [stands, true, null],
    [{ ...stands, on: false }, false, null],
    [{ ...stands, there: false, version: null }, false, null],
    [null, false, null],
  ];
  for (const [said, left, wanted] of cases) assert.equal(wornVersion(said, left), wanted, JSON.stringify([said, left]));
});

test('what part.style says is read as how the sheet stands, and anything else as nothing', () => {
  assert.deepEqual(styledOf({ ...stands, by: 'user:ada' }), stands);
  assert.deepEqual(styledOf({ path: 'styles/custom.css', there: false, on: true }), { path: 'styles/custom.css', project: null, there: false, on: true, version: null });
  for (const said of [null, 'styles/custom.css', { path: 'styles/custom.css', there: 'yes', on: true }, { there: true, on: true }]) {
    assert.equal(styledOf(said), null, JSON.stringify(said));
  }
});
