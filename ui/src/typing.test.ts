import assert from 'node:assert/strict';
import { test } from 'node:test';
import { projectOfCard, typingLine, writesThere } from './typing.ts';

test('a turn writes where it was asked when a message asked it or it goes on with a channel or a thread', () => {
  const cases: [Parameters<typeof writesThere>[0], boolean][] = [
    [{ kind: 'message', thread: 'channel:c1' }, true],
    [{ kind: 'message' }, true],
    [{ kind: 'task', thread: 'thread:m1' }, true],
    [{ kind: 'consult', thread: 'channel:c1' }, true],
    [{ kind: 'task', thread: 'lane:shop-2' }, false],
    [{ kind: 'task', thread: 'channelled:x' }, false],
    [{}, false],
  ];
  for (const [turn, writes] of cases) assert.equal(writesThere(turn), writes, JSON.stringify(turn));
});

test('a card is of the longest project whose name and a dash begin it and a number ends it', () => {
  assert.equal(projectOfCard('shop-front-3', ['shop', 'shop-front']), 'shop-front');
  assert.equal(projectOfCard('shop-3', ['shop', 'shop-front']), 'shop');
  assert.equal(projectOfCard('shop-front', ['shop']), null);
  assert.equal(projectOfCard('mill-3', ['shop']), null);
});

test('the line names everyone up to three, and counts the rest', () => {
  assert.equal(typingLine([]), null);
  assert.equal(typingLine(['Ada']), 'Ada is typing…');
  assert.equal(typingLine(['Ada', 'Nell']), 'Ada and Nell are typing…');
  assert.equal(typingLine(['a', 'b', 'c']), 'a, b and c are typing…');
  assert.equal(typingLine(['a', 'b', 'c', 'd']), 'a, b and 2 others are typing…');
});
