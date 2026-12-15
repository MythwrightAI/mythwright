import assert from 'node:assert/strict';
import { test } from 'node:test';
import { headingsOf } from './contents.ts';
import { read } from './prose.ts';
import { NESTED, openTab, opened, sameBefore, STARTER, tabMoved, tabsKey, tabsOf, tabsPlaced, tabsPlacedOf, tabsTextOf } from './tabsblock.ts';
import { parsed } from './write/markdown.ts';
import { drawTopic } from './topicsite.ts';

const titles = (text: string) => {
  const found = tabsOf(text);
  return 'tabs' in found ? found.tabs.map((tab) => tab.heading.spans.map((span) => ('text' in span ? span.text : '')).join('')) : found.wrong;
};

const DAY = ['# Thursday', '', 'Before the tabs.', '', '````tabs', '## Notes', 'A quiet day.', '', '### Later', 'More.', '## News', '```button', 'text: Read', 'to: /news', '```', '## Markets', '````', '', '## After', 'Under it.'].join('\n');

test('each second-level heading of a tabs block is a tab, holding what is under it to the next', () => {
  assert.deepEqual(titles('## Notes\nA quiet day.\n## News\n\n## Markets'), ['Notes', 'News', 'Markets']);
  assert.deepEqual(titles(STARTER), ['Notes', 'News', 'Markets']);
  const found = tabsOf('## Notes\nWords.\n\n### Deeper\nMore.\n## News\n```text\n## not a tab\n```');
  assert.ok('tabs' in found);
  assert.deepEqual(
    found.tabs.map((tab) => tab.blocks.map((block) => block.is)),
    [['text', 'heading', 'text'], ['code']],
    'a smaller heading, and a line of code that looks like one, stay in their tab',
  );
});

test('a tabs block with words before its first tab, or with no tab, says what is wrong', () => {
  const wrong = (text: string) => String(titles(text));
  assert.match(wrong('Words first.\n## Notes'), /A tab begins at a second-level heading/);
  assert.match(wrong('# One\n### Two'), /A tab begins/);
  assert.match(wrong(''), /Tabs are second-level headings/);
  assert.deepEqual(titles('\n\n## Notes\n'), ['Notes'], 'empty lines before the first tab are nothing');
});

test("a tabs block's headings are the page's headings, in the order they stand, and its Contents list them", () => {
  assert.deepEqual(
    headingsOf(read(DAY)).map((heading) => [heading.level, heading.title, heading.slug]),
    [
      [1, 'Thursday', 'thursday'],
      [2, 'Notes', 'notes'],
      [3, 'Later', 'later'],
      [2, 'News', 'news'],
      [2, 'Markets', 'markets'],
      [2, 'After', 'after'],
    ],
  );
  // A block that does not read as tabs is a block of code, and has no headings of the page.
  assert.deepEqual(headingsOf(read('````tabs\nWords first.\n## Notes\n````')), []);
  assert.deepEqual(opened(read('```text\n## Notes\n```')).map((block) => block.is), ['code']);
});

test('the arrows move along the row and round it, Home and End go to its ends, and nothing else moves', () => {
  const cases: [string, number, number | null][] = [
    ['ArrowRight', 0, 1],
    ['ArrowRight', 2, 0],
    ['ArrowDown', 1, 2],
    ['ArrowLeft', 0, 2],
    ['ArrowUp', 2, 1],
    ['Home', 2, 0],
    ['End', 0, 2],
    ['Enter', 1, null],
    ['a', 1, null],
  ];
  for (const [key, at, to] of cases) assert.equal(tabMoved(key, at, 3), to, `${key} from ${at}`);
  assert.equal(tabMoved('ArrowRight', 0, 0), null);
});

test('the tab open is the one last chosen while it is still there, else the first', () => {
  const names = ['Notes', 'News', 'Markets'];
  assert.equal(openTab(names, null), 0);
  assert.equal(openTab(names, 'Markets'), 2);
  assert.equal(openTab(names, 'Weather'), 0);
  assert.equal(tabsKey('@-topics-3', names), '@-topics-3|Notes|News|Markets');
  assert.notEqual(tabsKey('@-topics-3', names), tabsKey('@-topics-3', ['Notes', 'News']), 'tabs renamed are kept apart');
  assert.equal(tabsKey('@-topics-3', names, 1), '@-topics-3|Notes|News|Markets|#2', 'a second block of the same tabs is kept apart');
});

test('where nothing draws a row of tabs (a page on a site), every tab is drawn one after another under its heading', () => {
  const { html } = drawTopic({ id: '@-topics-1', title: 'Thursday', body: DAY });
  const order = ['Before the tabs.', '>Notes<', 'A quiet day.', '>Later<', '>News<', 'Read', '>Markets<', '>After<'].map((words) => html.indexOf(words));
  assert.ok(order.every((at) => at >= 0), `every part drawn: ${html}`);
  assert.deepEqual([...order].sort((a, b) => a - b), order, 'in the order written');
  assert.ok(!html.includes('role="tablist"'), 'no row of tabs that nothing could choose in');
  assert.ok(!html.includes('```'), 'none of it drawn as its code');
});

test('in the editor, two tabs blocks of the same names on a page are kept apart as a page read keeps them', () => {
  const page = parsed(['````tabs', '## Notes', 'One.', '## News', '````', '', 'Between.', '', '```tabs', '## Other', '```', '', '```tabs', '## Notes', 'Two.', '## News', '```'].join('\n'));
  // The first is typed in place (card 1486), the others blocks of code in a page's part, each said by its tabs.
  const blocks: { pos: number; text: string }[] = [];
  page.forEach((child, pos) => {
    const text = tabsTextOf(child);
    if (text !== null) blocks.push({ pos, text });
  });
  assert.deepEqual(
    blocks.map(({ pos, text }) => sameBefore(page, pos, text)),
    [0, 0, 1],
    'the second block of Notes and News is the second of its names, and one of other names is the first of its own',
  );
  // Handed to its drawing and read back, as the editor draws it, and words alone are a block with none before it.
  assert.deepEqual(tabsPlacedOf(tabsPlaced('## Notes\nTwo.', 1)), { text: '## Notes\nTwo.', same: 1, nested: false });
  assert.deepEqual(tabsPlacedOf(tabsPlaced('## Notes\nTwo.', 0, true)), { text: '## Notes\nTwo.', same: 0, nested: true });
  assert.deepEqual(tabsPlacedOf('## Notes\nTwo.'), { text: '## Notes\nTwo.', same: 0, nested: false });
  assert.notEqual(tabsKey('p', ['Notes', 'News'], 0), tabsKey('p', ['Notes', 'News'], 1));
});

test('tabs inside a tab are not drawn as tabs: they are shown as their code, as the daemon reads them', () => {
  const { html } = drawTopic({ id: '@-topics-1', title: 'Thursday', body: '`````tabs\n## Outer\nWords.\n\n````tabs\n## Inner\nDeeper.\n````\n`````' });
  assert.ok(html.includes('data-lang="tabs"') && html.includes('## Inner') && !/>Inner</.test(html), `the inner tabs shown as their code, and no heading of the page: ${html}`);
  assert.ok(NESTED.startsWith('Tabs inside a tab'), 'and where the client says why, it says so');
  assert.ok(/>Outer</.test(html), 'the outer tab drawn');
});
