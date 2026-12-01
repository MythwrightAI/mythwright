import assert from 'node:assert/strict';
import { test } from 'node:test';
import { edited, freshened, freshId, idsIn, inserted, moved, pathTo, placeOf, redone, removed, undone, whereToPut, withName, withProp, withStyle } from './designedit.ts';
import type { Written } from './designedit.ts';

const screen: Written = {
  name: 'home',
  device: 'phone',
  root: {
    id: 'root',
    kind: 'frame',
    style: { display: 'flex' },
    children: [
      { id: 'title', kind: 'text', props: { text: 'Hi' } },
      { id: 'row', kind: 'frame', children: [{ id: 'a', kind: 'text' }, { id: 'b', kind: 'text' }] },
      { id: 'go', kind: 'instance', props: { component: 'button', props: {} } },
    ],
  },
};
const order = (one: Written, id: string) => (pathTo(one.root, id)!.at(-1)!.children as { id: string }[]).map((child) => child.id);

test('a node is found by its id, with where it is', () => {
  assert.deepEqual(pathTo(screen.root, 'b')!.map((node) => node.id), ['root', 'row', 'b']);
  assert.equal(pathTo(screen.root, 'nowhere'), null);
  assert.deepEqual(placeOf(screen, 'row'), { parent: 'root', at: 1, count: 3 });
  assert.equal(placeOf(screen, 'root'), null);
  assert.deepEqual(idsIn(screen.root), ['root', 'title', 'row', 'a', 'b', 'go']);
});

test('a style, a prop and a name are set and taken away, and nothing else changes', () => {
  const red = withStyle(screen, 'title', 'color', '{color.accent}');
  assert.deepEqual(pathTo(red.root, 'title')!.at(-1)!.style, { color: '{color.accent}' });
  assert.equal(pathTo(screen.root, 'title')!.at(-1)!.style, undefined, 'what it was made from is as it was');
  assert.equal(pathTo(withStyle(red, 'title', 'color', null).root, 'title')!.at(-1)!.style, undefined);
  assert.deepEqual(pathTo(withProp(screen, 'title', 'text', 'Hello').root, 'title')!.at(-1)!.props, { text: 'Hello' });
  assert.equal(pathTo(withName(screen, 'row', ' Row ').root, 'row')!.at(-1)!.name, 'Row');
  assert.deepEqual(withStyle(screen, 'nowhere', 'color', 'red'), screen);
});

test('a node moved among its siblings, into another, and never into itself', () => {
  assert.deepEqual(order(moved(screen, 'title', 'root', 2), 'root'), ['row', 'go', 'title']);
  assert.deepEqual(order(moved(screen, 'go', 'root', 0), 'root'), ['go', 'title', 'row']);
  const into = moved(screen, 'title', 'row', 1);
  assert.deepEqual(order(into, 'row'), ['a', 'title', 'b']);
  assert.deepEqual(order(into, 'root'), ['row', 'go']);
  assert.deepEqual(moved(screen, 'row', 'a', 0), screen, 'not into what is in it');
  assert.deepEqual(moved(screen, 'root', 'row', 0), screen, 'the root stays the root');
});

test('what is put in or pasted is given fresh ids, where the selection says', () => {
  assert.equal(freshId('title', ['title', 'title-2']), 'title-3');
  assert.equal(freshId('a b!', []), 'a-b');
  const copy = freshened({ id: 'row', kind: 'frame', children: [{ id: 'a', kind: 'text' }] }, idsIn(screen.root));
  assert.deepEqual(idsIn(copy), ['row-2', 'a-2']);
  assert.deepEqual(whereToPut(screen, 'row'), { parent: 'row', at: 2 }, 'into a frame');
  assert.deepEqual(whereToPut(screen, 'title'), { parent: 'root', at: 1 }, 'after a text');
  assert.deepEqual(whereToPut(screen, null), { parent: 'root', at: 3 });
  const put = inserted(screen, 'root', 1, { id: 'title', kind: 'text' });
  assert.equal(put.id, 'title-2');
  assert.deepEqual(order(put.screen, 'root'), ['title', 'title-2', 'row', 'go']);
  assert.deepEqual(order(removed(screen, ['row', 'go', 'root']), 'root'), ['title'], 'the root is never taken out');
});

test('undo puts back the text before an edit and redo the one after, exactly', () => {
  let history = { past: [] as string[], future: [] as string[] };
  history = edited(history, 'one');
  history = edited(history, 'two');
  const back = undone(history, 'three')!;
  assert.equal(back.text, 'two');
  const again = redone(back.history, 'two')!;
  assert.equal(again.text, 'three');
  assert.equal(undone({ past: [], future: [] }, 'x'), null);
  assert.deepEqual(edited(back.history, 'two').future, [], 'an edit after an undo leaves nothing to redo');
});
