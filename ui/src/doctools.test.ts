import assert from 'node:assert/strict';
import { test } from 'node:test';
import { DOC_TABS, detailsOf, docTabs, gearSaid, tabOf } from './doctools.ts';
import type { Known } from './doctools.ts';

test('the drawer of a document has Details, Comments and History, in the order a topic\'s drawer has them', () => {
  assert.deepEqual(
    DOC_TABS.map(({ name }) => name),
    ['Details', 'Comments', 'History'],
  );
});

test('a document of a library has all three tabs, any other Details alone', () => {
  assert.deepEqual(docTabs(true), ['details', 'comments', 'history']);
  assert.deepEqual(docTabs(false), ['details']);
});

test('the tab that shows is the one kept among those the drawer has, and Details otherwise', () => {
  assert.equal(tabOf('details'), 'details');
  assert.equal(tabOf('history'), 'history');
  assert.equal(tabOf('comments'), 'comments');
  assert.equal(tabOf(undefined), 'details');
  assert.equal(tabOf('media'), 'details');
  assert.equal(tabOf(3), 'details');
  assert.equal(tabOf('comments', false), 'details');
});

test('the gear is called what its drawer holds', () => {
  assert.equal(gearSaid(true), 'Details, comments and history');
  assert.equal(gearSaid(false), 'Details');
});

const known: Known = {
  path: 'docs/guides/install.md',
  library: 'Shop docs',
  size: '1.2 kB',
  lines: 40,
  edited: 'Last edited by Ada · 2 min ago',
  public: false,
  marks: true,
  comments: 3,
};

test('Details says where the document is, its library, how big it is, when it was changed, whether it is public and how many comments it has', () => {
  assert.deepEqual(detailsOf(known), [
    ['Path', 'docs/guides/install.md'],
    ['Library', 'Shop docs'],
    ['Size', '1.2 kB · 40 lines'],
    ['Changed', 'Last edited by Ada · 2 min ago'],
    ['Public', 'No'],
    ['Comments', '3'],
  ]);
  assert.deepEqual(detailsOf({ ...known, public: true }).find(([what]) => what === 'Public'), ['Public', 'Yes: written out when its library is']);
  assert.deepEqual(detailsOf({ ...known, public: null }).find(([what]) => what === 'Public'), ['Public', 'Reading']);
});

test('Details says nothing of what is not known: no time, no mark where the library has none, no count before the history is read', () => {
  const said = detailsOf({ ...known, size: null, lines: 1, edited: null, marks: false, public: null, comments: null });
  assert.deepEqual(said, [
    ['Path', 'docs/guides/install.md'],
    ['Library', 'Shop docs'],
    ['Size', '1 line'],
  ]);
  assert.deepEqual(detailsOf({ ...known, comments: 0 }).at(-1), ['Comments', 'None yet']);
});
