import assert from 'node:assert/strict';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { effect } from '@preact/signals';
import { REDUCED, following, lessMotion, still } from './reduced.ts';
import type { Asked } from './reduced.ts';

/** A media query that answers `matches`, and is changed by `change`, as the browser's is when the setting is. */
function asked(matches: boolean): Asked & { change(to: boolean): void } {
  const heard: ((event: { matches: boolean }) => void)[] = [];
  return {
    matches,
    addEventListener: (_type, listener) => void heard.push(listener),
    change(to) {
      this.matches = to;
      for (const one of heard) one({ matches: to });
    },
  };
}

test('it says what the system says as the page opens', () => {
  assert.equal(following(asked(true)).value, true);
  assert.equal(following(asked(false)).value, false);
});

test('a setting changed while the page is open is heard, both ways', () => {
  const system = asked(false);
  const less = following(system);
  system.change(true);
  assert.equal(less.value, true);
  system.change(false);
  assert.equal(less.value, false);
});

test('whatever follows the signal is told of the change', () => {
  const system = asked(false);
  const less = following(system);
  const seen: boolean[] = [];
  const stop = effect(() => void seen.push(less.value));
  system.change(true);
  system.change(true);
  system.change(false);
  stop();
  assert.deepEqual(seen, [false, true, false]);
});

test('where nothing can be asked (no window) less movement is not asked for', () => {
  assert.equal(following(null).value, false);
  assert.equal(typeof matchMedia, 'undefined');
  assert.equal(lessMotion.value, false);
  assert.equal(still(), false);
});

test('it asks in the style sheet\'s words', () => {
  assert.equal(REDUCED, '(prefers-reduced-motion: reduce)');
});

test('nothing else in the client asks the browser itself', () => {
  const asking: string[] = [];
  const walk = (folder: string): void => {
    for (const name of readdirSync(folder)) {
      const path = join(folder, name);
      if (statSync(path).isDirectory()) walk(path);
      else if (/\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name) && name !== 'reduced.ts' && readFileSync(path, 'utf8').includes('prefers-reduced-motion')) asking.push(path);
    }
  };
  walk(new URL('.', import.meta.url).pathname);
  assert.deepEqual(asking, []);
});
