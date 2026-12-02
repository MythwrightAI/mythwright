import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cardRelease, markedReleased, releaseCards, releaseOf, releaseSaid, releaseUnmade, releasesOf, stateSaid } from './releasing.ts';
import type { Row } from './table.ts';

const release = (number: number, data: Record<string, unknown>): Row => ({ id: `shop-releases-${number}`, number, data, position: number, created: 0, updated: 0 });
const RELEASES = [release(1, { title: '0.3.0', state: 'staging' }), release(2, { title: ' ' }), release(3, { title: '0.4.0', state: 'shipped' })];
const COLUMNS = ['backlog', 'ready', 'doing', 'review', 'done'];

test("a board's releases are kept in the table its own Release names, and a board without one keeps none", () => {
  assert.equal(releasesOf([{ name: 'release', kind: 'record', of: ['releases'] }]), 'releases');
  assert.equal(releasesOf([{ name: 'release', kind: 'record', of: ['releases'], added: true }]), null, 'a column somebody added under that name is theirs');
  assert.equal(releasesOf([{ name: 'kind', kind: 'record', of: ['kinds'] }]), null);
});

test('a release is said by its title and where it stands, planned where it says nothing it can stand at', () => {
  assert.deepEqual(releaseOf(RELEASES[0]!), { id: 'shop-releases-1', title: '0.3.0', state: 'staging' });
  assert.deepEqual(releaseOf(RELEASES[1]!), { id: 'shop-releases-2', title: 'shop-releases-2', state: 'planned' });
  assert.equal(releaseOf(RELEASES[2]!).state, 'planned');
  assert.deepEqual(['planned', 'staging', 'released', undefined].map(stateSaid), ['Planned', 'In staging', 'Released', 'Planned']);
});

test('a card goes out in the release it names, and in none where it names none or one no longer there', () => {
  assert.equal(cardRelease({ release: 'shop-releases-1' }, RELEASES)?.title, '0.3.0');
  assert.equal(cardRelease({ release: 'shop-releases-9' }, RELEASES), null);
  assert.equal(cardRelease({ release: '' }, RELEASES), null);
  assert.equal(cardRelease({ part_of: 'shop-1' }, RELEASES), null, "a card part of another goes out in its own, not that one's");
  assert.equal(cardRelease(undefined, RELEASES), null);
});

test("a card's form leaves Release out while the board has no release and the card names none", () => {
  const field = { name: 'release' };
  assert.equal(releaseUnmade(field, [], undefined), true);
  assert.equal(releaseUnmade(field, undefined, ''), true);
  assert.equal(releaseUnmade(field, RELEASES, undefined), false, 'once there is one, every card has the field');
  assert.equal(releaseUnmade(field, [], 'shop-releases-1'), false, 'a card that names one is shown it');
  assert.equal(releaseUnmade({ name: 'kind' }, [], undefined), false);
  assert.equal(releaseUnmade({ name: 'release', added: true }, [], undefined), false);
});

test("a release's cards are counted by the column each is in, in the board's order, done being its last", () => {
  const cards = [
    ...Array.from({ length: 8 }, (_, i) => ({ id: `shop-${i + 1}`, title: `Done ${i + 1}`, status: 'done', more: { release: 'shop-releases-1' } })),
    ...Array.from({ length: 3 }, (_, i) => ({ id: `shop-${i + 9}`, title: `Looked at ${i + 1}`, status: 'review', more: { release: 'shop-releases-1' } })),
    { id: 'shop-12', title: 'Elsewhere', status: 'done', more: { release: 'shop-releases-3' } },
    { id: 'shop-13', title: 'In none', status: 'doing', more: {} },
  ];
  const by = releaseCards('shop-releases-1', cards, COLUMNS);
  assert.deepEqual(by.map((one) => [one.column, one.cards.length]), [['review', 3], ['done', 8]]);
  assert.equal(releaseSaid(by, COLUMNS), '8 of 11 done, 3 in review');
  const one = releaseCards('shop-releases-3', cards, COLUMNS);
  assert.equal(releaseSaid(one, COLUMNS), '1 of 1 done');
  assert.equal(releaseSaid(releaseCards('shop-releases-2', cards, COLUMNS), COLUMNS), '', 'nothing for a release no card goes out in');
  // A card in a column the board no longer has is still counted, after the rest.
  const gone = releaseCards('shop-releases-1', [{ id: 'shop-20', title: 'Old', status: 'icebox', more: { release: 'shop-releases-1' } }, ...cards], COLUMNS);
  assert.deepEqual(gone.map((one) => one.column), ['review', 'done', 'icebox']);
});

test('marking a release released writes where it stands and the day, and the tag only where one is given', () => {
  assert.deepEqual(markedReleased('2026-12-19', ' v0.3.0 '), { state: 'released', released: '2026-12-19', tag: 'v0.3.0' });
  assert.deepEqual(markedReleased('2026-12-19', ''), { state: 'released', released: '2026-12-19' });
});
