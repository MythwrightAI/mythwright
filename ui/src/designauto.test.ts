import assert from 'node:assert/strict';
import { test } from 'node:test';
import { across, gapOf, hugged, inFlow, notesOf, placedFreely, resized, sizedAs, thereOf, unwrapped, widerSays, wrapped } from './designauto.ts';
import type { Written } from './designedit.ts';
import { pathTo } from './designedit.ts';

const list = [
  { name: 'phone', width: 390 },
  { name: 'tablet', width: 768 },
  { name: 'desktop', width: 1280 },
];

const screen = (): Written => ({
  root: {
    id: 'root',
    kind: 'frame',
    children: [
      { id: 'card', kind: 'frame', style: { width: '600px', position: 'absolute', left: '10px', top: '20px' } },
      { id: 'a', kind: 'text' },
      { id: 'b', kind: 'text' },
      { id: 'c', kind: 'text' },
    ],
  },
});
const node = (tree: Written, id: string) => pathTo(tree.root, id)!.at(-1)!;

test('a resize comes to Fill onto its parent, Hug onto what its content needs, and pixels anywhere else', () => {
  assert.equal(sizedAs(398, 400, 120), 'fill');
  assert.equal(sizedAs(124, 400, 120), 'hug');
  assert.equal(sizedAs(250.4, 400, 120), 250);
});

test('only the screen’s own frame and the widest write the style itself', () => {
  assert.equal(thereOf(list, null), null);
  assert.equal(thereOf(list, 'desktop'), null);
  assert.equal(thereOf(list, 'phone'), 'phone');
});

test('Hug at a narrower breakpoint writes auto where a wider style says a size, and takes it away at the base', () => {
  const at = hugged(screen(), 'card', list, 'phone', 'width');
  assert.deepEqual(node(at, 'card').at, { phone: { width: 'auto' } });
  assert.equal(widerSays(screen(), 'card', list, 'phone', 'width'), true);
  const base = hugged(screen(), 'card', list, null, 'width');
  assert.equal((node(base, 'card').style as Record<string, unknown>).width, undefined);
  // Where nothing wider says a height, Hug at a breakpoint says nothing there either.
  assert.equal(node(hugged(screen(), 'card', list, 'phone', 'height'), 'card').at, undefined);
});

test('Fill is 100% and a size in pixels is written at the breakpoint edited', () => {
  assert.deepEqual(node(resized(screen(), 'a', list, 'tablet', 'width', 'fill'), 'a').at, { tablet: { width: '100%' } });
  assert.deepEqual(node(resized(screen(), 'a', list, null, 'height', 80), 'a').style, { height: '80px' });
});

test('Place in flow writes static at a breakpoint where a wider style places it freely, and takes the placing away at the base', () => {
  const at = inFlow(screen(), 'card', list, 'phone');
  assert.deepEqual(node(at, 'card').at, { phone: { position: 'static', left: 'auto', top: 'auto' } });
  const base = inFlow(screen(), 'card', list, null);
  assert.deepEqual(node(base, 'card').style, { width: '600px' });
});

test('Place freely writes its edges where it is drawn, at the breakpoint edited', () => {
  assert.deepEqual(node(placedFreely(screen(), 'a', 'phone', { left: 12.4, top: 30 }), 'a').at, { phone: { position: 'absolute', left: '12px', top: '30px' } });
});

test('nodes side by side are wrapped in a row that wraps, nodes one under another in a column, at the first one’s place', () => {
  const boxes = [
    { x: 0, y: 0, width: 50, height: 20 },
    { x: 60, y: 0, width: 50, height: 20 },
  ];
  assert.equal(across(boxes), true);
  assert.equal(gapOf(boxes, true), 10);
  const made = wrapped(screen(), ['b', 'c'], true, 10);
  assert.ok(!('wrong' in made));
  const children = (node(made.screen, 'root').children as { id: string }[]).map((one) => one.id);
  assert.deepEqual(children, ['card', 'a', made.id]);
  const frame = node(made.screen, made.id);
  assert.deepEqual(frame.style, { display: 'flex', 'flex-direction': 'row', 'flex-wrap': 'wrap', gap: '10px' });
  assert.deepEqual((frame.children as { id: string }[]).map((one) => one.id), ['b', 'c']);
  assert.ok('wrong' in wrapped(screen(), ['b', 'root'], false, 8));
  // And the frame taken away again: its children in its place, in their order.
  const back = unwrapped(made.screen, made.id);
  assert.ok(!('wrong' in back));
  assert.deepEqual((node(back.screen, 'root').children as { id: string }[]).map((one) => one.id), ['card', 'a', 'b', 'c']);
});

test('the inspector notes a node placed freely and a width wider than the narrowest breakpoint, and refuses neither', () => {
  assert.deepEqual(notesOf({ position: 'absolute', width: '600px' }, list), ['Placed freely: it does not move as the page narrows.', 'Wider than phone (390px).']);
  assert.deepEqual(notesOf({ width: '100%' }, list), []);
});
