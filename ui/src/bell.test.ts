import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LOG_TALLEST, LOG_WIDTH, bellCalled, elsewhereOf, elsewhereSays, happened, listedOf, placed, stepTo } from './bell.ts';
import type { Line } from './inbox.ts';

const ME = 'user:acct_nell';

function line(id: string, over: Partial<Line> = {}, said: Partial<NonNullable<Line['said']>> = {}): Line {
  return {
    id,
    owner: ME,
    kind: 'named',
    about: `msg_${id}`,
    place: 'ch_general',
    from: 'user:acct_mira',
    why: 'named',
    count: 1,
    created: 10,
    raised: 10,
    read: null,
    away: null,
    said: { author: 'user:acct_mira', author_name: 'Mira', body: `@nell look at ${id}`, thread: null, created: 10, channel_name: 'general', ...said },
    ...over,
  };
}

test('the bell is called unread, with no number, where anything waits on it, and says how many wait out of sight', () => {
  assert.equal(bellCalled(0, 0), 'Notifications');
  assert.equal(bellCalled(3, 0), 'Notifications, unread');
  assert.equal(bellCalled(0, 1), 'Notifications, and 1 unread in a channel of another workspace');
  assert.equal(bellCalled(2, 5), 'Notifications, unread, and 5 unread in channels of another workspace');
});

test('the log lists the bell as it is given, leaving an archived conversation to the inbox', () => {
  const archived = line('z', { kind: 'message' }, { conversation: true, channel_archived: true, channel_title: 'Old' });
  const lines = [line('a'), archived, line('b', { read: 5 })];
  assert.deepEqual(listedOf(lines), [lines[0], lines[2]]);
});

test('a line says what happened in a few words after who it is from', () => {
  assert.equal(happened(line('a')), 'named you in #general');
  assert.equal(happened(line('b', {}, { thread: 'msg_root' })), 'named you in #general, in a thread');
  const conversation = line('c', { kind: 'message' }, { conversation: true, channel_title: 'Lunch', members: [] });
  assert.equal(happened(conversation), 'wrote to you in Lunch');
  const told = line('t', { kind: 'told', from: 'bot:conductor', says: 'The build is green', said: undefined });
  assert.equal(happened(told), 'told you');
  const given = line('g', { kind: 'given', from: 'user:acct_ada', says: 'Ada gave you shop-12', said: undefined });
  assert.equal(happened(given), 'gave you a card');
  const record = { record: 'rec_1', project: 'shop', table: 'board', title: 'Fix the till', who: 'Mira', body: '@nell see', seq: 4, created: 10 };
  assert.equal(happened(line('d', { kind: 'commented', said: undefined, on_record: record })), 'named you on Fix the till');
  assert.equal(happened(line('r', { why: 'replied' }, { thread: 'msg_root' })), 'replied to you in #general, in a thread');
  assert.equal(happened(line('s', { kind: 'commented', why: 'replied', said: undefined, on_record: { ...record, replied: 'Nell' } })), 'replied to you on Fix the till');
  const page = { ...record, project: '@', table: 'topics', title: 'Roadmap', path: ['Plans'] };
  assert.equal(happened(line('e', { kind: 'followed', said: undefined, on_record: { ...page, topic: 'record.commented', replied: 'Ann' } })), 'replied on Plans › Roadmap, in reply to Ann');
  assert.equal(happened(line('f', { kind: 'followed', said: undefined, on_record: { ...page, topic: 'record.commented' } })), 'commented on Plans › Roadmap');
  assert.equal(happened(line('g', { kind: 'followed', said: undefined, on_record: { ...page, topic: 'record.revised', did: 'Revised the page' } })), 'changed Plans › Roadmap');
  assert.equal(happened(line('h', { kind: 'following', why: 'digest', said: undefined })), 'what you follow changed');
  const notice = line('n', { kind: 'notice', why: 'card.added', about: 'card:shop-4', says: 'Odo added “Till” to the Shop board', said: undefined });
  assert.equal(happened(notice), 'Odo added “Till” to the Shop board');
});

test('a workspace where something waits is listed, the most first, and never the one showing', () => {
  const all = [
    { id: 'w1', name: 'Shop' },
    { id: 'w2', name: 'Annex' },
    { id: 'w3', name: 'Depot' },
    { id: 'w4', name: 'Barn' },
  ];
  const unread: Record<string, number> = { w1: 9, w2: 2, w3: 0, w4: 2 };
  assert.deepEqual(
    elsewhereOf(all, 'w1', (id) => unread[id] ?? 0).map((one) => one.id),
    ['w2', 'w4'],
  );
  assert.deepEqual(elsewhereOf(all, null, (id) => unread[id] ?? 0)[0], { id: 'w1', name: 'Shop', unread: 9 });
  assert.equal(elsewhereSays({ id: 'w2', name: 'Annex', unread: 1 }), '1 unread in a channel of Annex');
  assert.equal(elsewhereSays({ id: 'w2', name: 'Annex', unread: 3 }), '3 unread in channels of Annex');
});

test('the keyboard goes down and up the lines, to either end, and stays at an end', () => {
  assert.equal(stepTo(3, -1, 'ArrowDown'), 0);
  assert.equal(stepTo(3, -1, 'ArrowUp'), 2);
  assert.equal(stepTo(3, 0, 'ArrowDown'), 1);
  assert.equal(stepTo(3, 2, 'ArrowDown'), 2);
  assert.equal(stepTo(3, 0, 'ArrowUp'), 0);
  assert.equal(stepTo(3, 1, 'Home'), 0);
  assert.equal(stepTo(3, 1, 'End'), 2);
  assert.equal(stepTo(3, 1, 'Enter'), null);
  assert.equal(stepTo(0, -1, 'ArrowDown'), null);
});

test('the log drops under the bell with its right edge at the bell, and never past the window', () => {
  // A wide window: as wide as it is, under the bell, right edges together.
  assert.deepEqual(placed({ left: 1200, right: 1236, bottom: 37 }, 1360, 860), { left: 1236 - LOG_WIDTH, top: 41, width: LOG_WIDTH, maxHeight: LOG_TALLEST });
  // A bell nearer the left than the log is wide: the log keeps its width, its left at the gutter.
  assert.deepEqual(placed({ left: 100, right: 136, bottom: 37 }, 1360, 860).left, 8);
  // A phone: the window's width less a gutter each side.
  assert.deepEqual(placed({ left: 350, right: 390, bottom: 48 }, 390, 844), { left: 8, top: 52, width: 374, maxHeight: LOG_TALLEST });
  // A bell past the window's edge is not followed there.
  assert.equal(placed({ left: 1400, right: 1440, bottom: 37 }, 1360, 860).left + LOG_WIDTH, 1352);
});

test('the log is never taller than its most, and takes what a short window has below the bell', () => {
  assert.equal(placed({ left: 1200, right: 1236, bottom: 37 }, 1360, 2000).maxHeight, LOG_TALLEST);
  assert.equal(placed({ left: 1200, right: 1236, bottom: 37 }, 1360, 400).maxHeight, 400 - 41 - 8);
});
