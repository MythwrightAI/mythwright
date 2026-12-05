// One language (card 940; the owner, 2026-12-04, by DDD): a project is called a project wherever it is read, by people
// and in the code alike. "Resource group" was the word people were once to read for it; nothing the client draws says
// it, nor its page, nor a word of the client's own code or style.

import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const top = fileURLToPath(new URL('.', import.meta.url));

/** Every file of the client's own, its tests left out, and the page it is loaded in. */
function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sources(path);
    return /\.(ts|tsx|css|html)$/.test(entry.name) && !entry.name.endsWith('.test.ts') ? [path] : [];
  });
}

test('the client never says "resource group": a project is a project', () => {
  const files = [...sources(top), fileURLToPath(new URL('../index.html', import.meta.url))];
  assert.ok(files.length > 100, `the client's files are read, got ${files.length}`);
  const saying = files.filter((file) => /resource[\s-]+groups?/i.test(readFileSync(file, 'utf8')));
  assert.deepEqual(saying, [], 'files that say "resource group"');
});
