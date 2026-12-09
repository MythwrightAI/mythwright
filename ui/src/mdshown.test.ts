import assert from 'node:assert/strict';
import { test } from 'node:test';
import { BESIDE, besideMarked, drawnBeside, isMarkdown, ledTo, linkNowhereSaid, pictureNowhereSaid, shownFrom } from './mdshown.ts';
import type { Led } from './mdshown.ts';

test('a file is Markdown by what its name ends in, else by its type', () => {
  const cases: [string, string, boolean][] = [
    ['notes.md', 'text/plain', true],
    ['NOTES.MD', 'application/octet-stream', true],
    ['guide.markdown', '', true],
    ['notes', 'text/markdown; charset=utf-8', true],
    ['notes', 'text/x-markdown', true],
    ['notes.mdx', 'text/plain', false],
    ['till.log', 'text/plain', false],
    ['readme.md.bak', 'text/plain', false],
  ];
  for (const [name, media, is] of cases) assert.equal(isMarkdown({ name, media }), is, `${name} ${media}`);
});

test('Formatted is shown until Source is chosen, and anything else kept is read as Formatted', () => {
  assert.equal(shownFrom(null), 'formatted');
  assert.equal(shownFrom(undefined), 'formatted');
  assert.equal(shownFrom('formatted'), 'formatted');
  assert.equal(shownFrom('source'), 'source');
  assert.equal(shownFrom('Source'), 'formatted');
  assert.equal(shownFrom(''), 'formatted');
});

const BESIDE_FILES = [
  { id: 'a1', name: 'notes.md', media: 'text/markdown', size: 10 },
  { id: 'a2', name: 'steps.md', media: 'text/markdown', size: 10 },
  { id: 'a3', name: 'Till Shot.png', media: 'image/png', size: 10 },
  { id: 'a4', name: 'report.pdf', media: 'application/pdf', size: 10 },
];

test('a link leads to a heading of the file, a file beside it, an address as anywhere, or nowhere it can be opened', () => {
  const cases: [string, Led][] = [
    ['#prices', { as: 'within', slug: 'prices' }],
    ['#Prices and Costs', { as: 'within', slug: 'prices-and-costs' }],
    ['#prices%20now', { as: 'within', slug: 'prices-now' }],
    ['steps.md', { as: 'beside', one: BESIDE_FILES[1]! }],
    ['./steps.md', { as: 'beside', one: BESIDE_FILES[1]! }],
    ['steps.md#first', { as: 'beside', one: BESIDE_FILES[1]! }],
    ['Till%20Shot.png', { as: 'beside', one: BESIDE_FILES[2]! }],
    ['till shot.PNG', { as: 'beside', one: BESIDE_FILES[2]! }],
    ['report.pdf?x=1', { as: 'beside', one: BESIDE_FILES[3]! }],
    ['https://example.com/till', { as: 'away' }],
    ['mailto:ada@example.com', { as: 'away' }],
    ['attachment:ratt_1', { as: 'away' }],
    ['/board/shop', { as: 'away' }],
    ['docs/gone.md', { as: 'nowhere', path: 'docs/gone.md' }],
    ['../steps.md', { as: 'nowhere', path: '../steps.md' }],
    ['gone.md', { as: 'nowhere', path: 'gone.md' }],
    ['', { as: 'nowhere', path: '' }],
  ];
  for (const [to, led] of cases) assert.deepEqual(ledTo(to, BESIDE_FILES), led, to);
});

test('a file beside is drawn as a picture only where it is one', () => {
  assert.deepEqual(
    BESIDE_FILES.map((one) => drawnBeside(one)),
    [false, false, true, false],
  );
});

test('what is said of a link or a picture not beside the file names its path', () => {
  assert.equal(linkNowhereSaid('docs/gone.md'), 'docs/gone.md is not beside this file, so it cannot be opened here.');
  assert.equal(pictureNowhereSaid('Gone', 'missing.png'), '“Gone”: missing.png is not beside this file, so it is not shown.');
  assert.equal(pictureNowhereSaid('  ', 'missing.png'), 'missing.png is not beside this file, so it is not shown.');
});

test('a link to a path or a heading is marked to be read as one, and an address, a picture and code are left as written', () => {
  const cases: [string, string][] = [
    ['See [the steps](steps.md).', `See [the steps](${BESIDE}steps.md).`],
    ['[a](a.md)[b](#b)', `[a](${BESIDE}a.md)[b](${BESIDE}#b)`],
    ['[up](#prices "Prices")', `[up](${BESIDE}#prices "Prices")`],
    ['[web](https://example.com) and [here](/board/shop) and [mail](mailto:a@b.c)', '[web](https://example.com) and [here](/board/shop) and [mail](mailto:a@b.c)'],
    ['![The till](till.png)', '![The till](till.png)'],
    ['`[not](a.md)` but [this](b.md)', `\`[not](a.md)\` but [this](${BESIDE}b.md)`],
    ['```md\n[in code](a.md)\n```\n[after](b.md)', `\`\`\`md\n[in code](a.md)\n\`\`\`\n[after](${BESIDE}b.md)`],
    ['~~~~\n```\n[still code](a.md)\n~~~~\n[out](c.md)', `~~~~\n\`\`\`\n[still code](a.md)\n~~~~\n[out](${BESIDE}c.md)`],
    ['no links here', 'no links here'],
  ];
  for (const [text, marked] of cases) assert.equal(besideMarked(text), marked, text);
});

test('a link marked as beside leads as the path it was written as', () => {
  assert.deepEqual(ledTo(`${BESIDE}steps.md`, BESIDE_FILES), { as: 'beside', one: BESIDE_FILES[1]! });
  assert.deepEqual(ledTo(`${BESIDE}#prices`, BESIDE_FILES), { as: 'within', slug: 'prices' });
  assert.deepEqual(ledTo(`${BESIDE}docs/gone.md`, BESIDE_FILES), { as: 'nowhere', path: 'docs/gone.md' });
});
