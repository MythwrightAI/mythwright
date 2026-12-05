import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

/** Every source file of the client, but its tests. */
function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(ts|tsx)$/.test(name) && !/\.test\.tsx?$/.test(name) ? [path] : [];
  });
}

// `preact/compat` puts a hook on every element drawn once anything imports it, about a tenth of every drawing (cards
// 955, 957). What it did is said where it is meant: `onInput` on a box typed in, `onFocusIn` and `onFocusOut` where focus
// is heard as it moves within, `createPortal` from `preact`, `memo` from `memo.ts`.
test('nothing of the client imports preact/compat', () => {
  const root = new URL('.', import.meta.url).pathname;
  const importing = sources(root).filter((path) => /from ['"]preact\/compat['"]/.test(readFileSync(path, 'utf8')));
  assert.deepEqual(importing, []);
});
