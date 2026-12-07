import assert from 'node:assert/strict';
import { test } from 'node:test';
import { passesUnder } from './tabunder.ts';

const plus = { left: 100, right: 130 };

test('a tab under the + passes under it', () => assert.equal(passesUnder([{ left: 90, right: 120 }], plus), true));
test('a tab snug before the + does not', () => assert.equal(passesUnder([{ left: 20, right: 100 }], plus), false));
test('a tab touching it by a pixel does not', () => assert.equal(passesUnder([{ left: 20, right: 101 }, { left: 129, right: 200 }], plus), false));
test('with no + nothing passes under', () => assert.equal(passesUnder([{ left: 90, right: 120 }], null), false));
