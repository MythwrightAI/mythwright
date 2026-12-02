import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { arrangementOf, copyOf, copyRead, drawnOver, groupingFrom, hiddenOf, isEmpty, isLater, NOTHING_ARRANGED, shownAgain, takenUp, thingsFrom, withGrouping, withHidden, withThings } from './arranged.ts';
import type { Arrangement, ArrangementChange } from './arranged.ts';
import { LONGEST, NO_GROUPS, pinned, placed, withGroup } from './channelgroups.ts';
import type { Tab } from './tab.ts';

const table = JSON.parse(readFileSync(new URL('./arrangedcases.json', import.meta.url), 'utf8')) as { longest: number; cases: [unknown, string | null][] };

/** Work with two channels in it, one pinned, and a board pinned in Resources. */
function mine() {
  const made = withGroup(NO_GROUPS, 'Work')!;
  const grouping = pinned(placed(placed(made.grouping, 'c1', made.id), 'c2', made.id), 'c3', true);
  const things: Tab[] = [{ kind: 'board', project: 'shop' }, { kind: 'file', project: 'shop', path: 'docs/a b.md' }];
  return { grouping, things, arrangement: arrangementOf(grouping, things) };
}

test('a name is held to as many letters as the daemon keeps, by the same table it is held to', () => {
  assert.equal(LONGEST, table.longest);
  assert.equal(withGroup(NO_GROUPS, 'a'.repeat(LONGEST + 1)), null);
  assert.ok(withGroup(NO_GROUPS, 'a'.repeat(LONGEST)));
});

test('an arrangement the daemon keeps comes to the groups and things it says and back to itself', () => {
  for (const [arrangement, refused] of table.cases) {
    if (refused !== null) continue;
    const said = { ...NOTHING_ARRANGED, ...(arrangement as Partial<Arrangement>) };
    said.groups = said.groups.map((group) => ({ ...group, channels: group.channels ?? [] }));
    const back = arrangementOf(groupingFrom(said), thingsFrom(said));
    assert.deepEqual(back.groups, said.groups, JSON.stringify(arrangement));
    assert.deepEqual(back.pinned, said.pinned);
  }
});

test('groups, pins and things are kept as text and drawn as they were', () => {
  const { grouping, things, arrangement } = mine();
  assert.deepEqual(arrangement, {
    groups: [{ id: 'g1', name: 'Work', channels: ['c1', 'c2'] }],
    pinned: ['c3'],
    things: ['/board/shop', '/file/shop/docs/a%20b.md'],
  });
  assert.deepEqual(groupingFrom(arrangement), grouping);
  assert.deepEqual(thingsFrom(arrangement), things);
  assert.equal(groupingFrom(NOTHING_ARRANGED), NO_GROUPS);
});

test('an address that opens nothing kept to hand is passed over, and one said twice is drawn once', () => {
  const said = { ...NOTHING_ARRANGED, things: ['/board/shop', 'nonsense', '/reference', '/board/shop'] };
  assert.deepEqual(thingsFrom(said), [{ kind: 'board', project: 'shop' }]);
});

test('changing the groups leaves the things, and changing the things leaves the groups', () => {
  const { arrangement } = mine();
  const ungrouped = withGrouping(arrangement, NO_GROUPS);
  assert.deepEqual(ungrouped, { groups: [], pinned: [], things: arrangement.things });
  const unpinned = withThings(arrangement, []);
  assert.deepEqual([unpinned.groups, unpinned.pinned, unpinned.things], [arrangement.groups, arrangement.pinned, []]);
});

test('what a browser kept before is sent only where the account keeps nothing and the browser has something', () => {
  const { grouping, things, arrangement } = mine();
  assert.deepEqual(takenUp(null, { grouping, pinned: things }), { send: arrangement });
  assert.deepEqual(takenUp(NOTHING_ARRANGED, { grouping, pinned: things }), { send: null }, 'an account that keeps one, even empty, is not merged into');
  assert.deepEqual(takenUp(null, { grouping: NO_GROUPS, pinned: [] }), { send: null }, 'nothing is sent of nothing');
});

test('of two things heard, the later is the one written later', () => {
  assert.equal(isLater(2, 3), true);
  assert.equal(isLater(3, 3), false);
  assert.equal(isLater(3, 2), false);
});

test('an answer, or what another page says, coming in while later changes are on their way is drawn with them', () => {
  // c1 and c2 in Work; each carried out of it, the second before the first is answered.
  const { arrangement } = mine();
  const out =
    (channel: string): ArrangementChange =>
    (now) =>
      withGrouping(now, placed(groupingFrom(now), channel, null));
  const both = out('c2')(out('c1')(arrangement));
  const firstAnswered = out('c1')(arrangement);
  // Drawn as it came, the answer to the first put the second back in its group until it was answered too.
  assert.deepEqual(groupingFrom(firstAnswered).of, { c2: groupingFrom(arrangement).of.c2 });
  assert.deepEqual(drawnOver(firstAnswered, [out('c2')]), both);
  // What was kept before either (another page said it, or the account was read), with both still on their way.
  assert.deepEqual(drawnOver(arrangement, [out('c1'), out('c2')]), both);
  // Said of the account after the first was kept and before its answer came: the first made again changes nothing.
  assert.deepEqual(drawnOver(firstAnswered, [out('c1'), out('c2')]), both);
  // Nothing on its way: what the account keeps, as it is.
  assert.equal(drawnOver(arrangement, []), arrangement);
});

test('the browser copies nothing of a channel it does not list or a thing it knows to be gone, and all while nothing was read', () => {
  const { arrangement } = mine();
  const gone = (thing: Tab) => thing.kind === 'file';
  assert.deepEqual(copyOf(arrangement, new Set(['c1']), gone), {
    groups: [{ id: 'g1', name: 'Work', channels: ['c1'] }],
    pinned: [],
    things: ['/board/shop'],
  });
  assert.deepEqual(copyOf(arrangement, null, () => false), arrangement);
});

test('a copy is read back as it was, and what is not one is nothing', () => {
  const { arrangement } = mine();
  assert.deepEqual(copyRead(JSON.stringify(arrangement)), arrangement);
  for (const not of [null, '', '{', '7', '[]']) assert.equal(copyRead(not), null, String(not));
  assert.deepEqual(copyRead(JSON.stringify({ groups: [{ id: 'g1' }, { id: 'g2', name: 'Play', channels: ['c1', 4] }], pinned: 'c1' })), {
    groups: [{ id: 'g2', name: 'Play', channels: ['c1'] }],
    pinned: [],
    things: [],
  });
});

test('a line hidden from a project tree is hidden for that project alone, once, and shown again', () => {
  const { arrangement } = mine();
  const hid = withHidden(withHidden(arrangement, 'shop', 'blueprints', true), 'cafe', 'git', true);
  assert.deepEqual(hid.hidden, ['shop/blueprints', 'cafe/git']);
  assert.deepEqual(hiddenOf(hid, 'shop'), ['blueprints']);
  assert.deepEqual(hiddenOf(hid, 'sho'), [], 'a project whose id begins another is not that one');
  assert.deepEqual(withHidden(hid, 'shop', 'blueprints', true), hid, 'hidden again, it stays where it was');
  const table = withHidden(hid, 'shop', 'table:a/b', true);
  assert.deepEqual(hiddenOf(table, 'shop'), ['blueprints', 'table:a/b']);
  assert.deepEqual(hiddenOf(withHidden(table, 'shop', 'blueprints', false), 'shop'), ['table:a/b']);
  const again = shownAgain(table, 'shop');
  assert.deepEqual(again.hidden, ['cafe/git']);
  // Shown again entirely, it says nothing of what is hidden, as the daemon hands one that hides nothing.
  assert.deepEqual(shownAgain(again, 'cafe'), arrangement);
  assert.ok(!('hidden' in withHidden(arrangement, 'shop', 'git', false)));
});

test('what is hidden is kept through a change of the groups, in the browser copy, and read back from it', () => {
  const hid = withHidden(mine().arrangement, 'shop', 'git', true);
  assert.deepEqual(withGrouping(hid, NO_GROUPS).hidden, ['shop/git']);
  assert.deepEqual(withThings(hid, []).hidden, ['shop/git']);
  const copy = copyOf(hid, null, () => false);
  assert.deepEqual(copyRead(JSON.stringify(copy)), copy);
  assert.deepEqual(copyRead(JSON.stringify({ ...copy, hidden: ['shop/git', 7] }))?.hidden, ['shop/git']);
  assert.equal(isEmpty({ ...NOTHING_ARRANGED, hidden: ['shop/git'] }), false);
});
