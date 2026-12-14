import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { breakpointsOf } from './designbreakpoints.ts';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import { keyOf, keysRead, laidSheet, SHIPPED_BREAKPOINTS, styleMarks, withKey } from './blockstyles.ts';
import type { StyleKey, StyleLibrary, Styled } from './blockstyles.ts';
import { layoutOf, layoutText } from './layouts.ts';

interface Cases {
  library: { tokens: Record<string, string>; breakpoints: string[] };
  keys: { says: string; lang: Styled; keys: [string, string][]; library: boolean | 'none'; read: StyleKey[] }[];
  sheets: { says: string; widths: [string, number][]; css: string }[];
}

const CASES = JSON.parse(readFileSync(new URL('./blockstylecases.json', import.meta.url), 'utf8')) as Cases;
const LIBRARY: StyleLibrary = { kindOf: (path) => CASES.library.tokens[path] ?? null, breakpoints: CASES.library.breakpoints };
const NONE: StyleLibrary = { kindOf: () => null, breakpoints: [] };

test('a block’s keys are read as the daemon reads them, case for case', () => {
  for (const one of CASES.keys) {
    const library = one.library === true ? LIBRARY : one.library === 'none' ? NONE : null;
    assert.deepEqual(keysRead(one.lang, one.keys.map(([key, value]) => ({ key, value })), library), one.read, one.says);
  }
});

test('the sheet a block’s keys are laid out by at each width is the daemon’s, case for case', () => {
  for (const one of CASES.sheets) assert.equal(laidSheet(one.widths.map(([name, width]) => ({ name, width }))), one.css, one.says);
});

test('a key said at a width is read as its key and that width, and anything else at a width is no key', () => {
  assert.deepEqual(keyOf('spacing'), { name: 'spacing', at: null });
  assert.deepEqual(keyOf('at.phone.columns'), { name: 'columns', at: 'phone' });
  assert.equal(keyOf('at.phone.colour'), null);
  assert.equal(keyOf('at..columns'), null);
  assert.equal(keyOf('padding'), null);
});

test('a block’s keys are its own lines at its top, written back as they were, and read with the block', () => {
  const written = 'id: hero\nbackground: color.surface-raised\nspacing: space.8\nalign: centre\nat.phone.spacing: space.5\n# Tuesday, 9 December\nThree things today.';
  const read = layoutOf('section', written);
  assert.ok('layout' in read && read.layout.is === 'section');
  assert.deepEqual(read.layout.keys.map((one) => one.key), ['background', 'spacing', 'align', 'at.phone.spacing']);
  assert.equal(read.layout.text, '# Tuesday, 9 December\nThree things today.');
  assert.equal(layoutText(read.layout), written);
  const columns = layoutOf('columns', 'columns: 2\nat.phone.columns: 1\n## Doing\n- [ ] Ship the councils design\n---\n## Noted\nThe owner asked for a page builder.');
  assert.ok('layout' in columns && columns.layout.is === 'columns');
  assert.equal(columns.layout.columns.length, 2);
  assert.deepEqual(columns.layout.keys, [{ key: 'columns', value: '2' }, { key: 'at.phone.columns', value: '1' }]);
});

test('a key that does not read leaves the block drawn, and is said; a key said twice is words', () => {
  const read = layoutOf('section', 'align: middle\nalign: centre\nWords.');
  assert.ok('layout' in read && read.layout.is === 'section');
  assert.deepEqual(read.layout.keys, [{ key: 'align', value: 'middle', wrong: 'middle is no alignment: say start, centre or end.' }]);
  assert.equal(read.layout.text, 'align: centre\nWords.');
});

test('each key is worn as the custom properties the sheets read, a token as the variable of its place, and a wrong key not at all', () => {
  const site = (path: string) => `--${path.replaceAll('.', '-')}`;
  const marks = styleMarks(
    [
      { key: 'background', value: 'color.surface-raised' },
      { key: 'spacing', value: 'space.8' },
      { key: 'align', value: 'centre' },
      { key: 'at.phone.columns', value: '1' },
      { key: 'text', value: 'text.large' },
      { key: 'scheme', value: 'scheme.dark' },
      { key: 'width', value: 'full' },
      { key: 'align', value: 'middle', wrong: 'middle is no alignment: say start, centre or end.' },
    ],
    site,
  );
  assert.equal(marks.keys, 'background spacing align phone:columns text scheme width');
  assert.equal(marks.style['--laid-bg'], 'var(--color-surface-raised)');
  assert.equal(marks.style['--laid-space'], 'var(--space-8)');
  assert.deepEqual([marks.style['--laid-align'], marks.style['--laid-place']], ['center', 'center']);
  assert.deepEqual([marks.style['--laid-columns-phone'], marks.style['--laid-least-phone']], ['1', '0px']);
  assert.equal(marks.style['--laid-text-size'], 'var(--text-large-font-size, var(--text-large))');
  assert.equal(marks.style['--laid-scheme-bg'], 'var(--scheme-dark-background)');
  assert.equal(marks.style['--laid-scheme-on-accent'], 'var(--scheme-dark-on-accent)');
  assert.equal(marks.style['--laid-width'], 'none');
  assert.equal(Object.keys(marks.style).length, 1 + 1 + 2 + 2 + 4 + 7 + 1);
});

test('the sheet holds a narrower width’s say below the next wider’s, the widest’s everywhere, and a preview at its width', () => {
  const sheet = laidSheet(SHIPPED_BREAKPOINTS, [{ selector: '.topic-page[data-preview="phone"]', width: 390 }]);
  assert.ok(sheet.includes('.laid:not([data-keys~="phone:columns"]) { --laid-columns-phone: initial; --laid-least-phone: initial; }'));
  assert.ok(sheet.includes('.laid { --laid-bg-now: var(--laid-bg-desktop, var(--laid-bg));'));
  assert.ok(sheet.includes('@media (max-width: 1279.98px) { .laid { --laid-bg-now: var(--laid-bg-tablet, var(--laid-bg-desktop, var(--laid-bg)));'));
  assert.ok(sheet.includes('@media (max-width: 767.98px) { .laid { --laid-bg-now: var(--laid-bg-phone, var(--laid-bg-tablet, var(--laid-bg-desktop, var(--laid-bg))));'));
  assert.ok(sheet.includes('.topic-page[data-preview="phone"] .laid { --laid-bg-now: var(--laid-bg-phone,'));
  assert.ok(sheet.indexOf('1279.98px') < sheet.indexOf('767.98px'), 'the narrower last, so that it wins');
});

const starter = JSON.parse(readFileSync(new URL('../../crates/design/starter/tokens.json', import.meta.url), 'utf8'));
const shipped = checkedTokens(starter) as Tokens;

test('the library that ships has a text size and a colour scheme for every key, and the widths a page of none is laid out at', () => {
  assert.equal('wrong' in shipped, false);
  assert.deepEqual(breakpointsOf(shipped), SHIPPED_BREAKPOINTS);
  const library: StyleLibrary = { kindOf: (path) => shipped.tokens.get(path)?.type ?? null, breakpoints: breakpointsOf(shipped).map((one) => one.name) };
  const every = (key: string, values: string[]) => {
    for (const value of values) assert.deepEqual(keysRead('cards', [{ key, value }], library), [{ key, value }], `${key}: ${value}`);
  };
  every('text', ['text.small', 'text.body', 'text.large', 'text.display']);
  every('scheme', ['scheme.light', 'scheme.dark', 'scheme.accent']);
  every('spacing', ['space.8']);
  every('at.phone.background', ['color.surface-raised']);
  for (const scheme of ['light', 'dark', 'accent']) {
    for (const colour of ['background', 'text', 'muted', 'accent', 'on-accent', 'border', 'raised']) assert.equal(shipped.tokens.get(`scheme.${scheme}.${colour}`)?.type, 'color', `scheme.${scheme}.${colour}`);
  }
});

test('the panel writes a key in its own line at the block’s top, changes the one that says it, and takes it out, the rest as it was', () => {
  const text = 'id: hero\nbackground: color.surface-raised\n# Who we are\nspacing: words, not a key';
  assert.equal(withKey(text, 'spacing', 'space.8'), 'id: hero\nbackground: color.surface-raised\nspacing: space.8\n# Who we are\nspacing: words, not a key');
  assert.equal(withKey(text, 'background', 'color.accent'), 'id: hero\nbackground: color.accent\n# Who we are\nspacing: words, not a key');
  assert.equal(withKey(text, 'background', null), 'id: hero\n# Who we are\nspacing: words, not a key');
  assert.equal(withKey('', 'at.phone.columns', '1'), 'at.phone.columns: 1');
  assert.equal(withKey('id: k3f9qa', 'align', 'centre'), 'id: k3f9qa\nalign: centre');
  assert.equal(withKey('Note: words first', 'align', 'centre'), 'align: centre\nNote: words first');
  assert.equal(withKey('align: centre', 'scheme', null), 'align: centre');
});
