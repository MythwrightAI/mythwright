import assert from 'node:assert/strict';
import { test } from 'node:test';
import { calledEmoji, EMOJI, emojiFound } from './emoji.ts';
import { ICON_COLOURS, iconOfPage, iconWritten, isIconName, pageIconOf, tagOf } from './pageicon.ts';
import type { TopicLine } from './topicpage.ts';

test('an icon is an emoji or a name of the set, as the daemon reads one, and anything else is the plain page', () => {
  // The cases of `icon_said` in the kernel's suite, as the field keeps what it says.
  const cases: [string | null | undefined, ReturnType<typeof pageIconOf>][] = [
    ['🚀', { kind: 'emoji', emoji: '🚀' }],
    [' 📘 ', { kind: 'emoji', emoji: '📘' }],
    ['👩‍💻', { kind: 'emoji', emoji: '👩‍💻' }],
    ['❤️', { kind: 'emoji', emoji: '❤️' }],
    ['book-open', { kind: 'icon', name: 'book-open', colour: null }],
    // In a colour of the theme's; one the client has no tag of is the text's.
    ['book-open:blue', { kind: 'icon', name: 'book-open', colour: 'blue' }],
    ['rocket:accent', { kind: 'icon', name: 'rocket', colour: 'accent' }],
    ['rocket:mauve', { kind: 'icon', name: 'rocket', colour: null }],
    ['rocket', { kind: 'icon', name: 'rocket', colour: null }],
    ['x2', { kind: 'icon', name: 'x2', colour: null }],
    ['', { kind: 'page' }],
    [null, { kind: 'page' }],
    [undefined, { kind: 'page' }],
    // What the daemon would not have from `topic icon`, written by a row's form: drawn plain, and nothing fails.
    ['book open', { kind: 'page' }],
    ['Book-Open', { kind: 'page' }],
    ['-book', { kind: 'page' }],
    ['🚀 rocket', { kind: 'page' }],
    ['🚀'.repeat(17), { kind: 'page' }],
    ['rocket:', { kind: 'page' }],
    ['rocket:blue:red', { kind: 'page' }],
    ['🚀:blue', { kind: 'page' }],
  ];
  for (const [said, is] of cases) assert.deepEqual(pageIconOf(said), is, String(said));
  assert.equal(isIconName('calendar-days'), true);
  assert.equal(isIconName('calendar--days'), false);
  assert.equal(isIconName('a'.repeat(65)), false);
});

test('every emoji offered is one, and is called by its first word', () => {
  assert.ok(EMOJI.length > 200, `${EMOJI.length}`);
  for (const [emoji] of EMOJI) assert.equal(pageIconOf(emoji).kind, 'emoji', emoji);
  assert.equal(new Set(EMOJI.map(([one]) => one)).size, EMOJI.length, 'none is offered twice');
  assert.equal(calledEmoji('🚀'), 'Rocket');
  assert.equal(calledEmoji('📘'), 'Blue book');
  assert.equal(calledEmoji('🫠'), '🫠', 'one not offered is called by itself');
});

test('emoji are found by the words they begin, then by any they hold, and typed themselves', () => {
  assert.equal(emojiFound('').length, EMOJI.length);
  assert.equal(emojiFound('rocket')[0], '🚀');
  assert.ok(emojiFound('book').includes('📘') && emojiFound('book').includes('📚'));
  assert.deepEqual(emojiFound('🚀'), ['🚀']);
  // `ship` begins a word of the rocket's and of the ship's; `hip` is only inside them, so comes after.
  const shipped = emojiFound('ship');
  assert.ok(shipped.indexOf('🚀') >= 0 && shipped.indexOf('🚢') >= 0);
  assert.deepEqual(emojiFound('green heart'), ['💚']);
  assert.deepEqual(emojiFound('qqqq'), []);
});

test('a page named by its id has the icon the pages read say, and the plain one where it is not among them', () => {
  const line = { id: '@-topics-2', icon: '📘' } as TopicLine;
  assert.deepEqual(iconOfPage([line], '@-topics-2'), { kind: 'emoji', emoji: '📘' });
  assert.deepEqual(iconOfPage([line], '@-topics-9'), { kind: 'page' });
});

test("an icon of the set is kept with its colour after a colon, and with none in the text's", () => {
  assert.equal(iconWritten('rocket', null), 'rocket');
  assert.equal(iconWritten('rocket', 'green'), 'rocket:green');
  for (const colour of ICON_COLOURS) assert.deepEqual(pageIconOf(iconWritten('rocket', colour)), { kind: 'icon', name: 'rocket', colour });
  assert.equal(tagOf('grey'), 0);
  assert.equal(tagOf('blue'), 4);
});
