import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { modelOf } from './modelblock.ts';

const CASES = JSON.parse(readFileSync(new URL('./modelcases.json', import.meta.url), 'utf8')) as { says: string; inside: string; block?: unknown; error?: string }[];

test('a model block is read as the client and a site both read it, case for case', () => {
  for (const one of CASES) {
    const read = modelOf(one.inside);
    if (one.error) assert.deepEqual(read, { wrong: one.error }, one.says);
    else assert.deepEqual(read, one.block, one.says);
  }
});
