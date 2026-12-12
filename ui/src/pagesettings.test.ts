import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { backgroundsOf, backgroundsWritten, offersOf, partsOf, settingsOf, settingWrong } from './pagesettings.ts';

const CASES = JSON.parse(readFileSync(new URL('./pagesettingcases.json', import.meta.url), 'utf8')) as [string, string, string | null][];

test('each page setting holds what it may, as the daemon reads it', () => {
  for (const [field, said, wrong] of CASES) assert.equal(settingWrong(field, said), wrong, `${field} = ${said}`);
});

test("a page's settings are read from its row, and what does not read is nothing said", () => {
  const settings = settingsOf({ page_template: ' article-page ', page_width: 'very wide', page_hero: 'title', page_backgrounds: 'header=color.a; footer=color.b' });
  assert.deepEqual(settings, { template: 'article-page', width: null, hero: 'title', backgrounds: [['header', 'color.a'], ['footer', 'color.b']], web: false, scheme: null, typeface: null, text: null });
  assert.equal(backgroundsWritten(settings.backgrounds), 'header=color.a; footer=color.b');
  assert.deepEqual(backgroundsOf(backgroundsWritten(settings.backgrounds)), settings.backgrounds);
});

test("a page's settings offer the library's templates, its widths, its colours and a template's parts", () => {
  const token = (path: string, type: string, value: unknown) => [path, { path, type, value }] as const;
  const tokens = {
    tokens: new Map([
      token('color.accent', 'color', '#4f46e5'),
      token('space.1', 'dimension', '4px'),
      token('width.wide', 'dimension', '1040px'),
      token('scheme.dark.background', 'color', '#111'),
      token('scheme.dark.text', 'color', '#eee'),
      token('scheme.half.background', 'color', '#222'),
      token('font.family.serif', 'fontFamily', ['Georgia', 'serif']),
      token('text.large', 'typography', { fontSize: '20px' }),
    ]),
  };
  assert.deepEqual(offersOf(tokens, [{ name: 'article-page', title: 'Article page' }]), {
    templates: [{ name: 'article-page', title: 'Article page' }],
    widths: [{ path: 'width.wide', value: '1040px' }],
    colours: ['color.accent', 'scheme.dark.background', 'scheme.dark.text', 'scheme.half.background'],
    // A scheme says a ground and its words: one with a ground alone is none.
    schemes: ['scheme.dark'],
    typefaces: ['font.family.serif'],
    texts: ['text.large'],
  });
  const root = { id: 'root', kind: 'frame', name: 'Page', children: [{ id: 'header', kind: 'frame', name: 'Header' }, { id: 'hero', kind: 'slot' }, { id: 'footer', kind: 'frame' }] };
  assert.deepEqual(partsOf(root), [{ id: 'root', name: 'Page' }, { id: 'header', name: 'Header' }, { id: 'footer', name: 'footer' }]);
});

test("a page's Web page switch is on only where its row says true, as the daemon reads it", () => {
  assert.equal(settingsOf({}).web, false, 'a page that says nothing is a plain document');
  assert.equal(settingsOf({ page_web: true }).web, true);
  assert.equal(settingsOf({ page_web: false }).web, false);
  assert.equal(settingsOf({ page_web: 'on' }).web, false, 'what does not read is nothing said');
});
