import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { SETTINGS_SECTIONS } from './settingsparts.ts';

test('every section Settings draws is a word an address may name, and every such word is a section it draws', () => {
  const page = readFileSync(new URL('./views/settings.tsx', import.meta.url), 'utf8');
  const drawn = [...page.matchAll(/\{ key: '([a-z-]+)', name:/g)].map((one) => one[1]);
  // A section written over several lines says its key on a line of its own.
  drawn.push(...[...page.matchAll(/^\s+key: '([a-z-]+)',$/gm)].map((one) => one[1]));
  assert.deepEqual([...new Set(drawn)].sort(), [...SETTINGS_SECTIONS].sort());
});
