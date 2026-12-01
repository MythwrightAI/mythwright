import assert from 'node:assert/strict';
import { test } from 'node:test';
import { checkedScreen } from './designscreen.ts';
import { componentName, detached, innerNode, madeComponent, overridesOf, reset, withPropAt, withStyleAt } from './designinstance.ts';
import type { Written } from './designedit.ts';
import { pathTo } from './designedit.ts';

const button = {
  name: 'button',
  props: [
    { name: 'label', type: 'text', default: 'Go' },
    { name: 'tone', type: 'choice', of: ['primary', 'ghost'], default: 'primary' },
  ],
  variants: [{ name: 'Ghost', props: { tone: 'ghost' } }],
  root: {
    id: 'root',
    kind: 'frame',
    props: { tag: 'button' },
    style: { background: '#4f46e5' },
    when: [{ if: { tone: 'ghost' }, style: { background: 'transparent' } }],
    children: [{ id: 'label', kind: 'text', name: 'Label', props: { text: '' }, binds: { text: 'label' } }],
  },
};
const card = {
  name: 'card',
  root: {
    id: 'root',
    kind: 'frame',
    children: [
      { id: 'title', kind: 'text', props: { text: 'Plan' } },
      { id: 'foot', kind: 'slot', props: { name: 'foot' }, children: [{ id: 'cta', kind: 'instance', props: { component: 'button' } }] },
    ],
  },
};
const components = new Map<string, unknown>([
  ['button', button],
  ['card', card],
]);

const screen = (): Written => ({
  name: 'home',
  device: 'phone',
  root: {
    id: 'root',
    kind: 'frame',
    children: [
      { id: 'buy', kind: 'instance', name: 'Buy', props: { component: 'button', variant: 'Ghost', props: { label: 'Buy' }, overrides: { label: { style: { color: 'red' } } } }, style: { width: '120px' } },
      { id: 'plan', kind: 'instance', props: { component: 'card' }, children: [{ id: 'title', kind: 'text', slot: 'foot', props: { text: 'Mine' } }] },
      { id: 'heading', kind: 'text', name: 'Heading', props: { text: 'Hello' }, style: { position: 'absolute', left: '8px', color: 'red' } },
      { id: 'lead', kind: 'text', props: { text: 'Lead' } },
    ],
  },
});

test('a node inside an instance is what is drawn there, with its override said beside it', () => {
  const label = innerNode(screen(), 'buy/label', components);
  assert.deepEqual(label?.node, { id: 'label', kind: 'text', name: 'Label', props: { text: 'Buy' }, style: { color: 'red' } });
  assert.deepEqual(label?.override, { style: { color: 'red' } });
  // The card's foot holds its button where it is given nothing, and what it is given where it is.
  const bare = { ...screen(), root: { id: 'root', kind: 'frame', children: [{ id: 'plan', kind: 'instance', props: { component: 'card', overrides: { 'cta/label': { text: 'Pick' } } } }] } };
  assert.deepEqual(innerNode(bare, 'plan/cta/label', components)?.node.props, { text: 'Pick' }, 'inside an instance inside one');
  assert.equal(innerNode(screen(), 'plan/cta/label', components), null, 'a slot given something draws it and not what it holds');
  assert.equal(innerNode(screen(), 'buy/root', components)?.node.id, 'buy', "the component's top node is the instance");
  assert.equal(innerNode(screen(), 'buy/nothing', components), null);
});

test('an override is set and reset by the path of its node, and one that comes to nothing is taken away', () => {
  let next = withPropAt(screen(), 'buy/label', 'text', 'Buy now');
  next = withStyleAt(next, 'plan/cta/label', 'color', '{color.danger}');
  const props = (id: string) => pathTo(next.root, id)!.at(-1)!.props as Record<string, unknown>;
  assert.deepEqual(props('buy').overrides, { label: { style: { color: 'red' }, text: 'Buy now' } });
  assert.deepEqual(props('plan').overrides, { 'cta/label': { style: { color: '{color.danger}' } } });
  assert.ok(!('wrong' in checkedScreen('home', next, null)), 'what is written checks');
  next = withStyleAt(withPropAt(next, 'buy/label', 'text', null), 'buy/label', 'color', null);
  assert.equal(props('buy').overrides, undefined);
  // A screen's own node is changed as it is.
  assert.deepEqual(pathTo(withStyleAt(screen(), 'lead', 'color', 'blue').root, 'lead')!.at(-1)!.style, { color: 'blue' });
});

test('reset all takes every override and prop of an instance away, and keeps its variant and its own style', () => {
  const buy = pathTo(reset(screen(), 'buy').root, 'buy')!.at(-1)!;
  assert.deepEqual(buy.props, { component: 'button', variant: 'Ghost' });
  assert.deepEqual(buy.style, { width: '120px' });
});

test('an override whose node is gone from the main component is kept and said to be unused', () => {
  const instance = { id: 'buy', kind: 'instance', props: { component: 'button', overrides: { label: { text: 'x' }, icon: { src: 'a.png' } } } };
  assert.deepEqual(overridesOf(instance, components), [
    { path: 'icon', unused: true },
    { path: 'label', unused: false },
  ]);
});

test('detaching an instance writes the plain nodes it comes to, its overrides laid in, its ids fresh in the screen', () => {
  const made = detached(screen(), 'plan', components);
  assert.ok('screen' in made);
  const plan = pathTo(made.screen.root, 'plan')!.at(-1)!;
  assert.equal(plan.kind, 'frame');
  // The component's `title` is the screen's given child's id too: one of them is made fresh.
  const ids = JSON.stringify(plan).match(/"id":"[^"]+"/g)!;
  assert.equal(new Set(ids).size, ids.length, ids.join(' '));
  assert.ok(!('wrong' in checkedScreen('home', made.screen, null)), 'what is written checks as a screen');
  const buy = detached(screen(), 'buy', components);
  assert.ok('screen' in buy);
  assert.deepEqual(pathTo(buy.screen.root, 'buy')!.at(-1), {
    id: 'buy',
    kind: 'frame',
    name: 'Buy',
    props: { tag: 'button' },
    style: { background: 'transparent', width: '120px' },
    children: [{ id: 'label', kind: 'text', name: 'Label', props: { text: 'Buy' }, style: { color: 'red' } }],
  });
  assert.deepEqual(detached(screen(), 'lead', components), { wrong: '`lead` is no instance to detach.' });
});

test('a selection made a component leaves an instance in its place that keeps where it was', () => {
  const made = madeComponent(screen(), ['heading'], 'heading', 'Heading');
  assert.ok('component' in made);
  assert.deepEqual(made.component, { name: 'heading', title: 'Heading', root: { id: 'heading', kind: 'text', name: 'Heading', props: { text: 'Hello' }, style: { color: 'red' } } });
  const left = pathTo(made.screen.root, made.instance)!.at(-1)!;
  assert.deepEqual(left, { id: 'heading', kind: 'instance', name: 'Heading', props: { component: 'heading' }, style: { position: 'absolute', left: '8px' } });
  const two = madeComponent(screen(), ['heading', 'lead'], 'intro', 'Intro');
  assert.ok('component' in two);
  assert.equal(((two.component.root as { children: unknown[] }).children).length, 2);
  assert.deepEqual((made.screen.root as { children: { id: string }[] }).children.map((one) => one.id), ['buy', 'plan', 'heading', 'lead']);
  assert.ok('wrong' in madeComponent(screen(), ['root'], 'x', 'X'));
  assert.equal(componentName('Hero banner 2'), 'hero-banner-2');
  assert.equal(componentName('2 cards'), 'cards');
});
