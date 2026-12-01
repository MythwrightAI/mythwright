import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { copyOf, copyRead, isEmpty, NOTHING_ARRANGED, withGrouping } from './arranged.ts';
import type { Arrangement } from './arranged.ts';
import { NO_GROUPS } from './channelgroups.ts';
import { drawnInPanel, everyoneId, foundPages, hiddenPins, LONGEST, mineId, narrowed, panelTabs, pinChecked, pinKey, pinOf, withMine, withUnseen } from './pinned.ts';
import type { Pinned, PublicPin } from './pinned.ts';

const table = JSON.parse(readFileSync(new URL('./pinnedcases.json', import.meta.url), 'utf8')) as { longest: number; cases: [unknown, string | null, string | null][] };

test('a pinned tab is known by the key the daemon knows it by, or refused in its sentence, case for case', () => {
  assert.equal(LONGEST, table.longest);
  assert.ok(table.cases.length > 20);
  for (const [said, key, refused] of table.cases) {
    const came = pinChecked(said);
    if (typeof came === 'string') assert.deepEqual([null, came], [key, refused], JSON.stringify(said));
    else assert.deepEqual([pinKey(came), null], [key, refused], JSON.stringify(said));
  }
});

test('a tab of the workbench is pinned by what names it and the view it shows, and what is not a page of it is not pinned', () => {
  assert.deepEqual(pinOf({ kind: 'table', project: 'shop', name: 'tickets' }, 'newest'), { kind: 'table', project: 'shop', name: 'tickets', view: 'newest' });
  assert.deepEqual(pinOf({ kind: 'activity' }, 'newest'), { kind: 'activity' });
  assert.deepEqual(pinOf({ kind: 'topic', id: 't-1', title: 'Notes' }), { kind: 'topic', id: 't-1', title: 'Notes' });
  assert.equal(pinOf({ kind: 'settings' }), null);
  assert.equal(pinOf({ kind: 'channel', id: 'c1' }), null);
  assert.equal(drawnInPanel({ kind: 'design', project: 'shop' }), false);
  assert.equal(drawnInPanel({ kind: 'board', project: 'shop' }), true);
});

const board: Pinned = { kind: 'board', project: 'shop' };
const activity: Pinned = { kind: 'activity' };
const pin = (tab: Pinned): PublicPin => ({ key: pinKey(tab), tab, by: 'user:ada', by_name: 'Ada', added: 1 });

test("the panel's own tabs come first, then the channel's pins the reader did not hide, then the reader's own there, each once", () => {
  let mine: Arrangement = withMine(NOTHING_ARRANGED, 'c1', activity, true);
  mine = withMine(mine, 'c2', board, true);
  mine = withMine(mine, 'c1', board, true);
  const ids = (arrangement: Arrangement) => panelTabs(['media', 'channel'], [pin(board), pin({ kind: 'api' })], arrangement, 'c1').map((one) => one.id);
  // Board is the channel's: it is shown once, as the channel's.
  assert.deepEqual(ids(mine), ['media', 'channel', everyoneId('board:shop'), everyoneId('api'), mineId('activity')]);
  // Hidden by the reader, the channel's is not shown, and theirs is.
  const hid = withUnseen(mine, 'c1', board, true);
  assert.deepEqual(ids(hid), ['media', 'channel', everyoneId('api'), mineId('activity'), mineId('board:shop')]);
  assert.deepEqual(hiddenPins([pin(board), pin({ kind: 'api' })], hid, 'c1').map((one) => one.key), ['board:shop']);
  assert.deepEqual(hiddenPins([pin(board)], hid, 'c2'), [], 'hidden in one channel, not in another');
  // Shown again, and unpinned: nothing of either is said where there is none.
  const back = withUnseen(hid, 'c1', board, false);
  assert.equal(back.unseen, undefined);
  const none = withMine(withMine(withMine(back, 'c1', activity, false), 'c1', board, false), 'c2', board, false);
  assert.equal(none.tabs, undefined);
  assert.ok(isEmpty(none));
});

test('pinning the same tab twice keeps it once, at the end', () => {
  const twice = withMine(withMine(withMine(NOTHING_ARRANGED, 'c1', activity, true), 'c1', board, true), 'c1', activity, true);
  assert.deepEqual(twice.tabs?.map((one) => pinKey(one.tab)), ['board:shop', 'activity']);
});

test("the Tools panel's parts of an arrangement are kept through every other change of it and in a browser's copy", () => {
  const arranged: Arrangement = { ...withMine(withUnseen(NOTHING_ARRANGED, 'c1', board, true), 'c1', activity, true), tools: ['media'] };
  assert.ok(!isEmpty(arranged));
  const grouped = withGrouping(arranged, NO_GROUPS);
  assert.deepEqual([grouped.tools, grouped.tabs, grouped.unseen], [arranged.tools, arranged.tabs, arranged.unseen]);
  const copied = copyRead(JSON.stringify(copyOf(arranged, null, () => false)));
  assert.deepEqual([copied?.tools, copied?.tabs, copied?.unseen], [arranged.tools, arranged.tabs, arranged.unseen]);
  assert.deepEqual(copyRead(JSON.stringify({ groups: [], pinned: [], things: [], tools: [] }))?.tools, [], 'none kept is said');
  assert.equal(copyRead(JSON.stringify({ groups: [], pinned: [], things: [] }))?.tools, undefined);
});

test('what is offered is narrowed by every word typed, in its name or its place, and what a search found is offered once', () => {
  const offers = [
    { title: 'Activity', where: 'The factory' },
    { title: 'Shop board', where: 'Shop' },
    { title: 'tickets analytics', where: 'Shop' },
  ];
  assert.deepEqual(narrowed(offers, '').length, 3);
  assert.deepEqual(narrowed(offers, 'shop BOARD').map((one) => one.title), ['Shop board']);
  assert.deepEqual(narrowed(offers, 'shop').length, 2);
  const found = foundPages([board, { kind: 'project', id: 'shop' }, { kind: 'project', id: 'shop' }], [{ id: 'x', group: 'pages', title: 'Shop board', tab: board }]);
  assert.deepEqual(found, [{ kind: 'project', id: 'shop' }]);
});
