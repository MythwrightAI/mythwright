import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lineOf } from './topicpage.ts';
import type { TopicLine } from './topicpage.ts';
import { crumbsOf, movedHereOrAway, namedIn, pathSaid, underOf } from './wikipage.ts';

const page = (number: number, title: string, parent: number | null = null, position = number): TopicLine =>
  lineOf({
    id: `@-topics-${number}`,
    number,
    position,
    data: { title, parent: parent === null ? null : `@-topics-${parent}` },
  });

// Two wikis of the same title (two workspaces'), a third, and pages under them.
const LINES = [
  page(1, 'Handbook'),
  page(2, 'Deploying', 1),
  page(3, 'Rolling back', 2),
  page(4, 'Getting started', 1),
  page(5, 'Handbook'),
  page(6, 'Rolling back', 5),
  page(7, 'Decisions'),
  page(8, 'Overview', 7),
  page(9, 'Overview', 7),
  page(10, 'Linker'),
  page(11, 'Gold', 3, 2),
  page(12, 'Mold', 3, 1),
];

test("an address by a page's words and number is the page of that number, whatever its title or wiki now", () => {
  const found = (wiki: string | null, name: string) => {
    const it = namedIn(LINES, wiki, name);
    return it === null ? null : 'found' in it ? it.found.id : it.several.map((one) => one.id);
  };
  assert.equal(found(null, 'rolling-back-3'), '@-topics-3');
  // Renamed since, or the words written otherwise: the number alone says which.
  assert.equal(found(null, 'rolled-forward-3'), '@-topics-3');
  assert.equal(found(null, '3'), '@-topics-3');
  // Two called the same, and two wikis of one title, are told apart by it.
  assert.equal(found(null, 'overview-9'), '@-topics-9');
  assert.equal(found(null, 'handbook-5'), '@-topics-5');
  // Under the words of a wiki, as an address of before put it: the number all the same.
  assert.equal(found('Decisions', 'rolling-back-6'), '@-topics-6');
  // A library's page is no page of a number.
  const library = lineOf({ id: 'shop-docs', data: { title: 'Decisions', kind: 'library', library: 'docs', project: 'shop' } });
  assert.deepEqual(namedIn([...LINES, library], null, 'decisions-7'), { found: LINES[6] });
});

test('the number wins over a title of before that ends in digits, and the title opens where no page has that number', () => {
  const lines = [...LINES, page(13, 'release-2026-12'), page(14, 'Release 2026-12'), page(15, 'release-99')];
  const found = (name: string) => {
    const it = namedIn(lines, null, name);
    return it === null ? null : 'found' in it ? it.found.id : it.several.map((one) => one.id);
  };
  // Page 12 is there: words that end in 12, written as a page's are, are page 12.
  assert.equal(found('release-2026-12'), '@-topics-12');
  // A title said whole, as an address of before said it, is the page called so.
  assert.equal(found('Release 2026-12'), '@-topics-14');
  // No page 99: the page called so.
  assert.equal(found('release-99'), '@-topics-15');
  assert.equal(found('nothing-99'), null);
});

test("a library's document is named by its id, and by its title where no page of a wiki is called so (card 1383)", () => {
  const note = (week: number, day: string) =>
    lineOf({ id: `lifeos-docs:2026:Q4:December:Week ${week}:${day}`, data: { title: day, kind: 'document', library: 'docs', project: 'lifeos', file: `docs/2026/Q4/December/Week ${week}/${day}.md` } });
  const folder = lineOf({ id: 'lifeos-docs:2026:Q4:December:Week 50', data: { title: 'Week 50', kind: 'folder', library: 'docs', project: 'lifeos' } });
  const lines = [...LINES, folder, note(50, '12-13-2026'), note(49, '12-7-2026'), note(50, '12-7-2026'), note(50, 'Overview')];
  const found = (name: string) => {
    const it = namedIn(lines, null, name);
    return it === null ? null : 'found' in it ? it.found.id : it.several.map((one) => one.id);
  };
  // An address of before that named today's note by its title, in a browser's history or its Recents: the note.
  assert.equal(found('12-13-2026'), 'lifeos-docs:2026:Q4:December:Week 50:12-13-2026');
  // By its id, as its address names it now.
  assert.equal(found('lifeos-docs:2026:Q4:December:Week 50:12-13-2026'), 'lifeos-docs:2026:Q4:December:Week 50:12-13-2026');
  // Two notes called so, in two weeks: which they are.
  assert.deepEqual(found('12-7-2026'), ['lifeos-docs:2026:Q4:December:Week 49:12-7-2026', 'lifeos-docs:2026:Q4:December:Week 50:12-7-2026']);
  // A folder is no document by its title, and pages of a wiki called so come first.
  assert.equal(found('Week 50'), null);
  assert.deepEqual(found('Overview'), ['@-topics-8', '@-topics-9']);
});

test('which page an address names: of its wiki first, then the one page of any wiki called so, and which they are where several are', () => {
  const found = (wiki: string | null, name: string) => {
    const it = namedIn(LINES, wiki, name);
    return it === null ? null : 'found' in it ? it.found.id : it.several.map((one) => one.id);
  };
  assert.equal(found('@-topics-1', 'rolling BACK'), '@-topics-3', 'whatever its capitals');
  assert.equal(found('@-topics-5', 'Rolling back'), '@-topics-6');
  // By the wiki's title, which two wikis share: the page called so of either.
  assert.deepEqual(found('Handbook', 'Rolling back'), ['@-topics-3', '@-topics-6']);
  assert.equal(found('Handbook', 'Gold'), '@-topics-11');
  // A wiki that has no page called so: the one page of any wiki that is (moved to another wiki, the old address opens it).
  assert.equal(found('Decisions', 'Gold'), '@-topics-11');
  assert.equal(found('No such wiki', 'Linker'), '@-topics-10');
  // An old address, a title alone.
  assert.equal(found(null, 'Getting started'), '@-topics-4');
  assert.deepEqual(found(null, 'Overview'), ['@-topics-8', '@-topics-9']);
  assert.equal(found(null, 'Nothing'), null);
  // An id is its page, wherever it is.
  assert.equal(found(null, '@-topics-12'), '@-topics-12');
  assert.equal(found('Decisions', '@-topics-12'), '@-topics-12');
  assert.equal(found(null, '@-topics-99'), null);
});

test('a long path keeps its wiki and the last two and folds the rest; a page is said by its path', () => {
  assert.deepEqual(crumbsOf(['a']), { shown: ['a'], folded: [] });
  assert.deepEqual(crumbsOf(['a', 'b', 'c']), {
    shown: ['a', 'b', 'c'],
    folded: [],
  });
  assert.deepEqual(crumbsOf(['a', 'b', 'c', 'd', 'e']), {
    shown: ['a', 'fold', 'd', 'e'],
    folded: ['b', 'c'],
  });
  assert.equal(pathSaid(['Handbook', 'Deploying'], 'Rolling back'), 'Handbook › Deploying › Rolling back');
  assert.equal(pathSaid([], 'Handbook'), 'Handbook');
});

test('the pages under a page in the order they stand, and whether a move is of a page here', () => {
  assert.deepEqual(underOf(LINES, '@-topics-3'), ['@-topics-12', '@-topics-11']);
  assert.deepEqual(underOf(LINES, '@-topics-4'), []);
  assert.ok(
    movedHereOrAway(
      {
        topic: 'topic.moved',
        data: {
          record: '@-topics-11',
          parent: '@-topics-3',
          was: { parent: '@-topics-2' },
        },
      },
      '@-topics-3',
    ),
  );
  assert.ok(
    movedHereOrAway(
      {
        topic: 'topic.moved',
        data: {
          record: '@-topics-11',
          parent: null,
          was: { parent: '@-topics-3' },
        },
      },
      '@-topics-3',
    ),
  );
  assert.ok(
    !movedHereOrAway(
      {
        topic: 'topic.moved',
        data: {
          record: '@-topics-11',
          parent: '@-topics-2',
          was: { parent: '@-topics-1' },
        },
      },
      '@-topics-3',
    ),
  );
  assert.ok(!movedHereOrAway({ topic: 'topic.revised', data: { record: '@-topics-3' } }, '@-topics-3'));
});
