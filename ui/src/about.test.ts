import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { ABOUT_TABS, ROOMY, asked, atOf, commitOf, facts, guideOfLink, guideShown, guidesOf, packageSaid, packagesOf, roomy, tabCalled } from './about.ts';

const guides = [
  { name: 'first-run', title: 'The first run' },
  { name: 'blueprints', title: 'Blueprints' },
];

test('the tabs are what the program is, its docs and what is technical of it, in that order', () => {
  assert.deepEqual([...ABOUT_TABS], ['about', 'docs', 'technical']);
  assert.equal(tabCalled('about', 'Factory'), 'What is Factory');
  assert.equal(tabCalled('docs', 'Factory'), 'Docs');
  assert.equal(tabCalled('technical', 'Factory'), 'Technical');
  // Before the name is read, the tab says what it is all the same.
  assert.equal(tabCalled('about', ''), 'What is this');
});

test('an address after its # asks for a tab, and under Docs a guide; anything else is the first tab', () => {
  assert.deepEqual(asked(''), { tab: 'about' });
  assert.deepEqual(asked(undefined), { tab: 'about' });
  assert.deepEqual(asked('docs'), { tab: 'docs' });
  assert.deepEqual(asked('docs/blueprints'), { tab: 'docs', guide: 'blueprints' });
  assert.deepEqual(asked('technical'), { tab: 'technical' });
  assert.deepEqual(asked('nonsense'), { tab: 'about' });
});

test('what the address says is the tab and the guide, and nothing for the first tab', () => {
  assert.equal(atOf('about'), '');
  assert.equal(atOf('docs'), 'docs');
  assert.equal(atOf('docs', 'views'), 'docs/views');
  assert.equal(atOf('technical', 'views'), 'technical');
  for (const at of ['', 'docs', 'docs/views', 'technical']) assert.equal(atOf(asked(at).tab, asked(at).guide), at);
});

test('the guide read is the one chosen where there is one, else the first', () => {
  assert.equal(guideShown(guides, 'blueprints')?.name, 'blueprints');
  assert.equal(guideShown(guides, 'gone')?.name, 'first-run');
  assert.equal(guideShown(guides, null)?.name, 'first-run');
  assert.equal(guideShown([], 'blueprints'), null);
});

test('a link in a guide leads to another guide listed, and nowhere else', () => {
  assert.equal(guideOfLink('blueprints.md', guides), 'blueprints');
  assert.equal(guideOfLink('./blueprints.md#a-heading', guides), 'blueprints');
  assert.equal(guideOfLink('architecture.md', guides), null);
  assert.equal(guideOfLink('../README.md', guides), null);
  assert.equal(guideOfLink('https://example.invalid/blueprints.md', guides), null);
});

test('a reading says only the guides and packages that are whole, and no packages where the reader was told none', () => {
  assert.deepEqual(guidesOf({ guides: [{ name: 'views', title: '' }, { name: '', title: 'x' }, null as never] }), [{ name: 'views', title: 'views' }]);
  assert.deepEqual(guidesOf(null), []);
  assert.equal(packagesOf({}), null);
  assert.deepEqual(packagesOf({ packages: [{ name: 'a', title: 'A', stands: 'came' }, { name: 'b', title: '', stands: 'own' }, { name: 'c', title: 'C', stands: 'what' as never }] }), [
    { name: 'a', title: 'A', stands: 'came' },
    { name: 'b', title: 'b', stands: 'own' },
  ]);
});

test('a package says whether it is the one that came', () => {
  assert.equal(packageSaid({ name: 'a', title: 'A', stands: 'came' }), 'The one that came with this version');
  assert.equal(packageSaid({ name: 'a', title: 'A', stands: 'differs' }), 'Differs from the one that came with this version');
  assert.equal(packageSaid({ name: 'a', title: 'A', stands: 'own' }), 'Installed from its own manifest');
  // A package has no version of its own: it is the one that came with the program's, which System › Version says (card 1116).
  assert.equal(packageSaid({ name: 'a', title: 'A', stands: 'came' }, '0.4.0'), 'The one that came with 0.4.0');
  assert.equal(packageSaid({ name: 'a', title: 'A', stands: 'differs' }, '0.4.0'), 'Differs from the one that came with 0.4.0');
});

test('a nightly says the commit it was built from, and a release none', () => {
  assert.equal(commitOf('0.1.0-nightly.20261124+abc1234'), 'abc1234');
  assert.equal(commitOf('0.4.0'), null);
  assert.equal(commitOf(undefined), null);
  assert.deepEqual(
    facts({ version: '0.1.0-nightly.20261124+abc1234' }).map((one) => [one.label, one.said]),
    [
      ['Version', '0.1.0-nightly.20261124+abc1234'],
      ['Commit', 'abc1234'],
    ],
  );
});

test('what is technical is said only where it is known, the data folder among it', () => {
  assert.deepEqual(facts({}), []);
  assert.deepEqual(
    facts({ version: '0.4.0', build: 'abc', runsFrom: 'installed', os: 'linux', arch: 'x86_64', profile: 'dev', data: '/srv/data' }).map((one) => one.label),
    ['Version', 'Client build', 'Runs from', 'System', 'Profile', 'Data folder'],
  );
  assert.deepEqual(facts({ version: '0.4.0', runsFrom: 'checkout' }), [
    { label: 'Version', said: '0.4.0' },
    { label: 'Runs from', said: 'the checkout it was built in' },
  ]);
});

test('a page the About page reads is made roomy by a style said after its own, and nothing else of it changes', () => {
  const page = '<!doctype html>\n<html><head><style>.page > * { max-width: var(--column); }</style></head><body class="page"><main><p>Hi</p></main></body></html>';
  const made = roomy(page);
  assert.ok(made.indexOf(ROOMY) > made.indexOf('max-width: var(--column); }</style>'), 'said after the page own style, so it holds');
  assert.equal(made.replace(ROOMY, ''), page);
  // Prose held to the reading width every page has, code and tables as wide as the room.
  assert.ok(ROOMY.includes('> :not(pre, table) { max-width: var(--column); }'));
  assert.ok(/main pre \{[^}]*max-width: 100cqw/.test(ROOMY));
  // A page with no head of its own is given it all the same.
  assert.equal(roomy('<p>Hi</p>'), `<p>Hi</p>${ROOMY}`);
});
