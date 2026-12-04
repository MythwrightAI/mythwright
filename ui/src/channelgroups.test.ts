import assert from 'node:assert/strict';
import { test } from 'node:test';
import { arranged, arrangedOf, groupingOf, headed, madeSaid, misnamed, NO_GROUPS, pinned, placed, renamed, withGroup, withoutGroup } from './channelgroups.ts';
import { arrangementOf } from './arranged.ts';

const channels = [{ id: 'c1' }, { id: 'c2' }, { id: 'c3' }, { id: 'c4' }];
const ids = (list: { id: string }[]) => list.map((one) => one.id);
/** What is listed, as each group's name and the channels under it. */
const listed = (groups: { group: { name: string }; channels: { id: string }[] }[]) => groups.map((one) => [one.group.name, ids(one.channels)]);

function work() {
  const made = withGroup(NO_GROUPS, ' Work ');
  assert.ok(made);
  return made;
}

test('with no groups the channels are listed as they always were', () => {
  const { loose, groups } = arranged(channels, NO_GROUPS);
  assert.deepEqual(ids(loose), ['c1', 'c2', 'c3', 'c4']);
  assert.deepEqual(groups, []);
});

test('a channel put in a group is listed under it, and the rest where they were, each in the order the channels come in', () => {
  const { grouping, id } = work();
  const put = placed(placed(grouping, 'c3', id), 'c1', id);
  const { loose, groups } = arranged(channels, put);
  assert.deepEqual(ids(loose), ['c2', 'c4']);
  assert.deepEqual(listed(groups), [['Work', ['c1', 'c3']]]);
});

test('a channel is in one group at a time, and taken out of its group is in none', () => {
  const first = work();
  const second = withGroup(first.grouping, 'Play');
  assert.ok(second);
  let put = placed(second.grouping, 'c2', first.id);
  put = placed(put, 'c2', second.id);
  assert.deepEqual(listed(arranged(channels, put).groups), [['Work', []], ['Play', ['c2']]]);
  put = placed(put, 'c2', null);
  assert.deepEqual(ids(arranged(channels, put).loose), ['c1', 'c2', 'c3', 'c4']);
  assert.equal(placed(put, 'c2', 'no-such-group').of.c2, undefined, 'a group that is not there is none');
});

test('a group has a name of its own: one of the same name is the same group, and a name of nothing makes none', () => {
  const { grouping, id } = work();
  assert.deepEqual(withGroup(grouping, 'work'), { grouping, id });
  assert.equal(withGroup(grouping, '   '), null);
  const second = withGroup(grouping, 'Play');
  assert.ok(second);
  assert.notEqual(second.id, id);
  assert.equal(renamed(second.grouping, second.id, 'Work'), second.grouping, 'not renamed to what another is called');
  assert.equal(renamed(second.grouping, second.id, ' '), second.grouping);
  assert.deepEqual(renamed(second.grouping, second.id, 'Later').groups.map((group) => group.name), ['Work', 'Later']);
  assert.deepEqual(renamed(second.grouping, id, 'WORK').groups.map((group) => group.name), ['WORK', 'Play'], 'its own name written another way');
});

test('a group taken away leaves its channels in none, and the other groups as they were', () => {
  const first = work();
  const second = withGroup(first.grouping, 'Play');
  assert.ok(second);
  const put = placed(placed(second.grouping, 'c1', first.id), 'c2', second.id);
  const left = withoutGroup(put, first.id);
  const { loose, groups } = arranged(channels, left);
  assert.deepEqual(ids(loose), ['c1', 'c3', 'c4']);
  assert.deepEqual(listed(groups), [['Play', ['c2']]]);
  // And one made after another was taken away is not given the name of one that is still there.
  const third = withGroup(left, 'Other');
  assert.ok(third);
  assert.notEqual(third.id, second.id);
});

test('a channel that is gone is not listed, and its group is still there to put others in', () => {
  const { grouping, id } = work();
  const put = placed(grouping, 'gone', id);
  const { loose, groups } = arranged(channels, put);
  assert.deepEqual(ids(loose), ['c1', 'c2', 'c3', 'c4']);
  assert.deepEqual(listed(groups), [['Work', []]]);
});

test('what was kept comes back as it was, and what is not a grouping comes back as none', () => {
  const { grouping, id } = work();
  const put = placed(grouping, 'c2', id);
  assert.deepEqual(groupingOf(JSON.stringify(put)), put);
  for (const not of [null, undefined, '', 'groups', '[]', '{"groups":"many"}', '42']) {
    assert.deepEqual(groupingOf(not), NO_GROUPS, String(not));
  }
  // What of it makes no sense is left out: a group with no name, the same group twice, a channel in a group that is not there.
  const odd = { groups: [{ id: 'g1', name: 'Work' }, { id: 'g1', name: 'Again' }, { id: 'g2', name: ' ' }, 7], of: { c1: 'g1', c2: 'g9', c3: 5 } };
  assert.deepEqual(groupingOf(JSON.stringify({ ...odd, pinned: ['c1', 'c1', 4] })), { groups: [{ id: 'g1', name: 'Work' }], of: { c1: 'g1' }, pinned: ['c1'] });
});

test('a pinned channel is listed at the top and nowhere else, and is where it was when it is no longer pinned', () => {
  const { grouping, id } = work();
  let put = placed(grouping, 'c3', id);
  put = pinned(pinned(put, 'c3', true), 'c2', true);
  let listing = arranged(channels, put);
  assert.deepEqual(ids(listing.pinned), ['c2', 'c3'], 'as the channels come, not as they were pinned');
  assert.deepEqual(ids(listing.loose), ['c1', 'c4']);
  assert.deepEqual(listed(listing.groups), [['Work', []]]);
  assert.deepEqual(pinned(put, 'c2', true).pinned, ['c3', 'c2'], 'pinned twice is pinned once');
  put = pinned(put, 'c3', false);
  listing = arranged(channels, put);
  assert.deepEqual(ids(listing.pinned), ['c2']);
  assert.deepEqual(listed(listing.groups), [['Work', ['c3']]], 'back in its group');
});

test('a pinned channel that is put in a group, or in none, is listed there and is no longer pinned', () => {
  const { grouping, id } = work();
  let put = pinned(pinned(grouping, 'c1', true), 'c2', true);
  put = placed(put, 'c1', id);
  put = placed(put, 'c2', null);
  const listing = arranged(channels, put);
  assert.deepEqual(ids(listing.pinned), []);
  assert.deepEqual(ids(listing.loose), ['c2', 'c3', 'c4']);
  assert.deepEqual(listed(listing.groups), [['Work', ['c1']]]);
  // One that is gone is not listed at the top either.
  assert.deepEqual(ids(arranged(channels, pinned(grouping, 'gone', true)).pinned), []);
});

test('where only some channels are listed, a group with none of them is not there, an empty one is, and nothing is forgotten', () => {
  let put = work().grouping;
  put = withGroup(put, 'Play')!.grouping;
  put = withGroup(put, 'Later')!.grouping;
  put = placed(placed(placed(put, 'c1', 'g1'), 'c2', 'g1'), 'c3', 'g2');
  put = pinned(put, 'c4', true);
  // Everything listed is what it always was.
  assert.deepEqual(arrangedOf(channels, put, () => true), arranged(channels, put));
  // Some of a group's: those of it that are listed.
  const some = arrangedOf(channels, put, (channel) => channel.id === 'c2' || channel.id === 'c4');
  assert.deepEqual(listed(some.groups), [['Work', ['c2']], ['Later', []]]);
  assert.deepEqual(ids(some.pinned), ['c4']);
  // None of a group's: the group is not drawn. One that never held anything is, to put something in.
  const none = arrangedOf(channels, put, (channel) => channel.id === 'c3');
  assert.deepEqual(listed(none.groups), [['Play', ['c3']], ['Later', []]]);
  assert.deepEqual(ids(none.pinned), []);
  assert.deepEqual(ids(none.loose), []);
  // And the grouping is what it was.
  assert.deepEqual(listed(arranged(channels, put).groups), [['Work', ['c1', 'c2']], ['Play', ['c3']], ['Later', []]]);
});

test('a channel made from a group\'s menu is kept at the end of that group, as one dragged there is', () => {
  const { grouping, id } = work();
  const put = placed(placed(grouping, 'c3', id), 'c1', id);
  const made = placed(put, 'made', id);
  assert.deepEqual(arrangementOf(made, []).groups[0]!.channels, ['c3', 'c1', 'made']);
  assert.equal(placed(put, 'made', 'gone').of.made, undefined, 'a group taken away meanwhile puts it in none');
});

test('what is said of a channel made from a group\'s menu: nothing where the group draws it, else where it went', () => {
  assert.equal(madeSaid('#news', 'Work', null), null);
  assert.equal(madeSaid('#news', 'Work', 'Shop front'), '#news is in Work, listed there while Shop front is showing.');
  assert.equal(madeSaid('Plans', null, null), 'Plans is in no group: the group it was made from is no longer there.');
  assert.equal(madeSaid('#news', null, 'Shop front'), '#news is in no group: the group it was made from is no longer there.');
});

/** Every heading the panel would draw, in order: the groups' then the projects'. */
const headings = (made: { groups: { group: { name: string } }[]; projects: { project: { name: string } }[] }) => [
  ...made.groups.map((one) => one.group.name),
  ...made.projects.map((one) => one.project.name),
];
const project = (id: string, name: string, ...inside: string[]) => ({ project: { id, name }, channels: inside.map((one) => ({ id: one })) });
const group = (id: string, name: string, ...inside: string[]) => ({ group: { id, name }, channels: inside.map((one) => ({ id: one })) });

test('a project named as a group is that group: its channels are listed there, after the group’s own, and no second heading reads the same', () => {
  const made = headed([group('g1', 'Orchard', 'c1', 'c2')], [project('orchard', 'orchard ', 'c3'), project('shop', 'Shop', 'c4')]);
  assert.deepEqual(headings(made), ['Orchard', 'Shop']);
  assert.deepEqual(ids(made.groups[0]!.channels), ['c1', 'c2', 'c3']);
  assert.deepEqual(made.groups[0]!.with, ['orchard ']);
  // A group with nothing of its own is still where the project's channels go.
  const empty = headed([group('g1', 'Shop')], [project('shop', 'Shop', 'c4')]);
  assert.deepEqual(listed(empty.groups), [['Shop', ['c4']]]);
  assert.deepEqual(empty.projects, []);
});

test('two projects of one name are told apart by the second’s id, and one named as the panel’s own headings by its own', () => {
  const made = headed([], [project('shop', 'Shop', 'c1'), project('shop-2', 'shop', 'c2'), project('pinned', 'Pinned', 'c3'), project('archive', 'ARCHIVED', 'c4')]);
  assert.deepEqual(headings(made), ['Shop', 'shop (shop-2)', 'Pinned (pinned)', 'ARCHIVED (archive)']);
});

test('a group named as the panel’s own headings says it is a group, and two groups of one name are one', () => {
  const made = headed([group('g1', 'pinned', 'c1'), group('g2', 'Work', 'c2'), group('g3', 'work', 'c3')], []);
  assert.deepEqual(listed(made.groups), [['pinned (group)', ['c1']], ['Work', ['c2', 'c3']]]);
});

/** The same, with the private channels among those inside said to be. */
const kept = <T extends { channels: { id: string }[] }>(one: T, ...ids: string[]) => ({ ...one, channels: one.channels.map((each) => ({ ...each, kept: ids.includes(each.id) })) });

test('what is private is not put in with what is open under one name: both are headed so, and the private one is locked', () => {
  // The group is open and the project's branch holds nothing but a private channel, which somebody has just been let into.
  const joined = headed([kept(group('g1', 'Orchard', 'c1'))], [kept(project('orchard', 'orchard', 'c2'), 'c2')]);
  assert.deepEqual(headings(joined), ['Orchard', 'orchard'], 'the names are as they were');
  assert.deepEqual([joined.groups[0]!.locked, joined.projects[0]!.locked], [false, true]);
  // The other way round: their own group is of private channels, and the project's are open.
  const other = headed([kept(group('g1', 'Shop', 'c1'), 'c1')], [kept(project('shop', 'Shop', 'c2'))]);
  assert.deepEqual([other.groups[0]!.locked, other.projects[0]!.locked], [true, false]);
  // Before: not listed for them, there is one heading, and nothing of it is marked.
  const before = headed([kept(group('g1', 'Orchard', 'c1'))], []);
  assert.deepEqual([headings(before), before.groups[0]!.locked], [['Orchard'], false]);
  // Private alone under its name, it is marked no more than any other; both private, they are one, as both open are.
  assert.equal(headed([], [kept(project('shop', 'Shop', 'c2'), 'c2')]).projects[0]!.locked, false);
  const both = headed([kept(group('g1', 'Shop', 'c1'), 'c1')], [kept(project('shop', 'Shop', 'c2'), 'c2')]);
  assert.deepEqual([both.groups.length, both.projects.length, both.groups[0]!.locked], [1, 0, false]);
});

test('no two headings are ever the same, however the names fall and whatever is private: alike in words, one is locked', () => {
  const names = ['A', 'a', 'A (a)', 'A (group)', 'Pinned', 'pinned (group)', 'B', 'b (b2)'];
  for (const first of names) {
    for (const second of names) {
      for (const third of names) {
        for (let shut = 0; shut < 32; shut++) {
          const inside = (n: number) => [{ id: `c${n}`, kept: (shut & (1 << (n - 1))) > 0 }];
          const made = headed(
            [{ group: { id: 'g1', name: first }, channels: inside(1) }, { group: { id: 'g2', name: second }, channels: inside(2) }],
            [{ project: { id: 'a', name: first }, channels: inside(3) }, { project: { id: 'b2', name: second }, channels: inside(4) }, { project: { id: 'b', name: third }, channels: inside(5) }],
          );
          const said = [
            ...made.groups.map((one) => `${one.group.name.trim().toLowerCase()}|${one.locked}`),
            ...made.projects.map((one) => `${one.project.name.trim().toLowerCase()}|${one.locked}`),
            'pinned|false',
            'archived|false',
          ];
          assert.equal(new Set(said).size, said.length, `${first}, ${second}, ${third}, ${shut}: ${said.join(' ; ')}`);
          const every = [...made.groups.flatMap((one) => ids(one.channels)), ...made.projects.flatMap((one) => ids(one.channels))].sort();
          assert.deepEqual(every, ['c1', 'c2', 'c3', 'c4', 'c5'], 'every channel is listed once');
        }
      }
    }
  }
});

test('a group is never named as a project or the panel’s own headings, nor renamed as another group, as the daemon refuses', () => {
  const { grouping, id } = work();
  const projects = ['Orchard', 'Shop'];
  assert.match(misnamed(grouping, ' orchard ', projects) ?? '', /the channels of the resource group Orchard are listed under that name already/);
  assert.match(misnamed(grouping, 'PINNED', projects) ?? '', /pinned to the top/);
  assert.match(misnamed(grouping, 'Archived', projects) ?? '', /archived under that name/);
  assert.equal(misnamed(grouping, 'Play', projects), null);
  // A new group called as one there is, is that one (`withGroup`); renamed as another, it is refused.
  assert.equal(misnamed(grouping, 'work', projects), null);
  const play = withGroup(grouping, 'Play');
  assert.ok(play);
  assert.match(misnamed(play.grouping, 'WORK', projects, play.id) ?? '', /There is already a group called Work/);
  // Its own name again, in other capitals, is its own: even one named so before a project took it.
  assert.equal(misnamed(grouping, 'WORK', ['Work'], id), null);
});
