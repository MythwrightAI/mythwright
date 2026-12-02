import assert from 'node:assert/strict';
import { test } from 'node:test';
import { freshened, freshId, idsIn, inserted, moved, nudged, pathTo, placeOf, removed, whereToPut, withName, withProp, withStyle } from './designedit.ts';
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

test('an arrow moves a node one place among its siblings, or by its edges where it is placed by them, drawn or not', () => {
  const down = { dx: 0, dy: 1, step: 1 };
  const up = { dx: 0, dy: -1, step: 1 };
  // Laid out among its siblings as it is drawn (`null`), and as its file says where its frame is being drawn again.
  for (const placed of [null, undefined]) {
    assert.deepEqual(order(nudged(screen, 'a', down, placed)!, 'row'), ['b', 'a'], String(placed));
    assert.deepEqual(order(nudged(nudged(screen, 'a', down, placed)!, 'a', up, placed)!, 'row'), ['a', 'b'], `and back: ${placed}`);
    assert.equal(nudged(screen, 'a', up, placed), null, 'the first goes no earlier');
    assert.equal(nudged(screen, 'b', down, placed), null, 'the last goes no later');
  }
  assert.equal(nudged(screen, 'root', down, undefined), null, 'the root stays where it is');
  assert.equal(nudged(screen, 'gone', down, undefined), null);
  // Placed by its edges: from where it is drawn, ten at a time with Shift; and from its style where it is not drawn.
  const free = withStyle(withStyle(withStyle(screen, 'title', 'position', 'absolute'), 'title', 'left', '20px'), 'title', 'top', '4px');
  const style = (one: Written) => pathTo(one.root, 'title')!.at(-1)!.style as Record<string, string>;
  assert.deepEqual(style(nudged(free, 'title', { dx: 1, dy: 0, step: 10 }, { left: 30, top: 8 })!), { position: 'absolute', left: '40px', top: '8px' });
  assert.deepEqual(style(nudged(free, 'title', up, undefined)!), { position: 'absolute', left: '20px', top: '3px' });
});
