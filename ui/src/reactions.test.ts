import assert from 'node:assert/strict';
import { test } from 'node:test';
import { colonTyping, mine, offeredEmoji, putEmoji, reacted, shortcodeFound, shortcodeOf, shortcodeWhole, whoReacted } from './reactions.ts';

const ada = { actor: 'user:ada', name: 'Ada' };
const walls = { actor: 'agent:walls', name: 'walls' };

test('a shortcode is the first word an emoji is found by, its spaces written as underscores', () => {
  assert.equal(shortcodeOf('👍'), 'thumbs_up');
  assert.equal(shortcodeOf('🎉'), 'party_popper');
  assert.equal(shortcodeOf('⏳'), 'hourglass_flowing');
  assert.equal(shortcodeOf('🫥'), null);
});

test('a colon at the start of a word with two letters after it begins a shortcode, and nothing else does', () => {
  assert.deepEqual(colonTyping(':th', 3), { from: 0, typed: 'th' });
  assert.deepEqual(colonTyping('well :Thumbs_u', 14), { from: 5, typed: 'thumbs_u' });
  assert.deepEqual(colonTyping('(:+1', 4), { from: 1, typed: '+1' });
  assert.equal(colonTyping(':t', 2), null, 'one letter is not enough: a time and a smiley are typed so');
  assert.equal(colonTyping('at 10:30', 8), null, 'a time is not a shortcode');
  assert.equal(colonTyping('http://x', 8), null);
  assert.equal(colonTyping(':th rest', 8), null, 'the caret is past it');
});

test('what a shortcode being typed finds begins with what its words begin with', () => {
  assert.equal(shortcodeFound('thumbs_u')[0], '👍');
  assert.ok(shortcodeFound('party').includes('🎉'));
  assert.equal(shortcodeFound('+1')[0], '👍');
  assert.ok(shortcodeFound('hourglass').includes('⏳'));
  assert.equal(shortcodeFound('qqqqzz').length, 0);
  assert.ok(shortcodeFound('heart', 3).length <= 3);
});

test('a shortcode closed with its colon becomes its emoji where one is called exactly that', () => {
  assert.deepEqual(shortcodeWhole('nice :tada:', 11), { from: 5, emoji: '🎉' });
  assert.deepEqual(shortcodeWhole(':thumbs_up:', 11), { from: 0, emoji: '👍' });
  assert.equal(shortcodeWhole(':thumbs:', 8), null, 'not a whole name of one');
  assert.equal(shortcodeWhole('10:30:', 6), null);
});

test('an emoji put in takes the place of what was typed for it, with a space after it where nothing follows', () => {
  assert.deepEqual(putEmoji('nice :ta', 8, 5, '🎉'), { text: 'nice 🎉 ', caret: 8 });
  assert.deepEqual(putEmoji('a :ta b', 5, 2, '🎉'), { text: 'a 🎉 b', caret: 4 });
  assert.deepEqual(putEmoji('ab', 1, 1, '👍'), { text: 'a👍 b', caret: 4 });
});

test('a reaction put on is counted under its emoji in the order each was first put, and taken off once', () => {
  let now = reacted([], '👍', ada, true);
  now = reacted(now, '🎉', walls, true);
  now = reacted(now, '👍', walls, true);
  assert.deepEqual(now, [
    { emoji: '👍', by: [ada, walls] },
    { emoji: '🎉', by: [walls] },
  ]);
  assert.deepEqual(reacted(now, '👍', ada, true), now, 'put on again, nothing changes');
  now = reacted(now, '🎉', walls, false);
  assert.deepEqual(now, [{ emoji: '👍', by: [ada, walls] }], 'the last of an emoji taken off takes the emoji away');
  assert.deepEqual(reacted(now, '🎉', ada, false), now, 'taken off where it is not, nothing changes');
  assert.ok(mine(now[0]!, 'user:ada'));
  assert.ok(!mine(now[0]!, 'user:bea'));
});

test('who reacted is said by name, the reader as You', () => {
  const both = { emoji: '👍', by: [ada, walls] };
  assert.equal(whoReacted(both), 'Ada and walls reacted 👍');
  assert.equal(whoReacted(both, 'user:ada'), 'You and walls reacted 👍');
  assert.equal(whoReacted(both, 'agent:walls'), 'You and Ada reacted 👍');
  assert.equal(whoReacted({ emoji: '🎉', by: [ada, walls, { actor: 'user:bea', name: 'Bea' }] }), 'Ada, walls and Bea reacted 🎉');
});

test('with nothing typed the recent emoji are offered first and once each', () => {
  const offered = offeredEmoji('', ['🎉', '👍']);
  assert.deepEqual(offered.slice(0, 2), ['🎉', '👍']);
  assert.equal(offered.filter((one) => one === '👍').length, 1);
  const found = offeredEmoji('party', ['👍']);
  assert.ok(found.includes('🎉') && !found.includes('👍'), 'what is typed finds, whatever was recent');
});
