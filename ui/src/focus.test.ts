import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

/** Every rule of the client's stylesheets: what stands before a `{`, split at its commas, and what is in it. */
function rules(): { file: string; selectors: string[]; body: string }[] {
  const here = new URL('.', import.meta.url);
  const found: { file: string; selectors: string[]; body: string }[] = [];
  for (const file of readdirSync(here).filter((name) => name.endsWith('.css'))) {
    for (const [, selector = '', body = ''] of readFileSync(new URL(file, here), 'utf8').matchAll(/([^{}]+)\{([^{}]*)\}/g)) found.push({ file, selectors: selector.split(','), body });
  }
  return found;
}

// Keys everywhere (card 664): one ring shows where the keyboard is, the theme's accent, the same in every place; it is
// drawn only where the keyboard was moved by keys (`:focus-visible`), so a press of the pointer marks nothing in it.
test('the ring that shows where the keyboard is, is the accent everywhere', () => {
  const found: string[] = [];
  for (const { file, selectors, body } of rules()) {
    const visible = selectors.filter((one) => /:focus-visible/.test(one));
    const ring = /outline(?:-color)?\s*:\s*([^;]*)/.exec(body)?.[1] ?? '';
    if (visible.length > 0 && /solid|var\(/.test(ring) && !/var\(--accent\)/.test(ring)) found.push(`${file}: ${visible.join(',').trim()} draws ${ring}`);
  }
  assert.deepEqual(found, []);
});

test('nothing is marked in the accent on a press of the pointer: only where the keys moved the keyboard', () => {
  const found: string[] = [];
  for (const { file, selectors, body } of rules()) {
    const pressed = selectors.filter((one) => /:focus(?![-\w])/.test(one) && !/:not\(:focus-visible\)/.test(one));
    if (pressed.length > 0 && /--accent/.test(body)) found.push(`${file}: ${pressed.join(',').trim()}`);
  }
  assert.deepEqual(found, []);
});
