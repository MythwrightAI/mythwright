import assert from 'node:assert/strict';
import { test } from 'node:test';
import { changed, interactionsAt, withInteractions } from './designinteract.ts';
import { backed, boundIn, chainOf, closed, easingOf, layered, msOf, navigated, opened, reversed, shownOf, started, tweened, withVariants } from './designplay.ts';
import type { Overlay } from './designplay.ts';
import type { Interaction } from './designprototype.ts';
import { checkedTokens } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import type { Json } from './designvalues.ts';

const hover: Interaction = { on: 'hover', do: 'swap', variant: 'Hover' };
const toPricing: Interaction = { on: 'tap', do: 'navigate', to: 'pricing' };
const back: Interaction = { on: 'tap', do: 'back' };
const button = {
  name: 'button',
  variants: [{ name: 'Hover', props: {} }],
  root: { id: 'root', kind: 'frame', interactions: [hover], children: [{ id: 'label', kind: 'text', props: { text: 'Go' }, interactions: [toPricing] }] },
};
const card = { name: 'card', root: { id: 'root', kind: 'frame', children: [{ id: 'media', kind: 'slot', props: { name: 'media' } }, { id: 'open', kind: 'instance', props: { component: 'button' } }] } };
const components = new Map<string, unknown>([
  ['button', button],
  ['card', card],
]);
const screen = {
  name: 'home',
  device: 'phone',
  root: {
    id: 'root',
    kind: 'frame',
    children: [
      { id: 'buy', kind: 'instance', props: { component: 'button' } },
      { id: 'plan', kind: 'instance', props: { component: 'card', overrides: { 'open/label': { interactions: [back] } } }, children: [{ id: 'pic', kind: 'image', slot: 'media', interactions: [toPricing] }] },
      { id: 'about', kind: 'text', props: { text: 'About' }, interactions: [{ on: 'key', key: 'a', do: 'scroll', to: 'buy' }] },
    ],
  },
} as Record<string, Json>;

test("what each drawn element does is found by the renderer's keys, and a swap swaps the instance it is said in", () => {
  const found = new Map(boundIn(screen.root, components).map((one) => [one.key, one]));
  assert.deepEqual([...found.keys()].sort(), ['about', 'buy', 'buy/label', 'pic', 'plan/open', 'plan/open/label']);
  // An instance does what its component's top node does; a node inside, what its component says of it.
  assert.deepEqual(found.get('buy'), { key: 'buy', interactions: [hover], swaps: 'buy' });
  assert.deepEqual(found.get('buy/label'), { key: 'buy/label', interactions: [toPricing], swaps: 'buy' });
  // Inside an instance inside another, what is overridden of it, swapping the inner instance.
  assert.deepEqual(found.get('plan/open'), { key: 'plan/open', interactions: [hover], swaps: 'plan/open' });
  assert.deepEqual(found.get('plan/open/label'), { key: 'plan/open/label', interactions: [back], swaps: 'plan/open' });
  // What is given to a slot is the screen's own node.
  assert.deepEqual(found.get('pic'), { key: 'pic', interactions: [toPricing], swaps: null });
  assert.equal(found.get('about')?.swaps, null);
});

test('a variant swapped to while played is the instance’s own, or an override of the one inside another', () => {
  const swapped = withVariants(screen, new Map([['buy', 'Hover'], ['plan/open', 'Hover']]));
  const children = (swapped.root as { children: Record<string, Record<string, Json>>[] }).children;
  assert.equal(children[0]!.props!.variant, 'Hover');
  assert.deepEqual((children[1]!.props!.overrides as Record<string, Json>).open, { variant: 'Hover' });
  assert.deepEqual((children[1]!.props!.overrides as Record<string, Json>)['open/label'], { interactions: [back] as unknown as Json });
  assert.equal(withVariants(screen, new Map()), screen, 'nothing swapped is the screen as it is');
});

test('the player goes to screens, opens and closes overlays, and back closes the overlay first, then the screen before', () => {
  const overlay: Overlay = { screen: 'menu', position: 'centre', anchor: null, backdrop: 'none', closeOutside: true, transition: null };
  let played = started('home');
  assert.equal(shownOf(played), 'home');
  played = navigated(played, 'pricing', { type: 'push', direction: 'left' });
  played = opened(played, overlay);
  assert.deepEqual(played.overlays.map((one) => one.screen), ['menu']);
  played = backed(played);
  assert.deepEqual(played.overlays, [], 'back closes the overlay');
  assert.equal(shownOf(played), 'pricing');
  played = backed(played);
  assert.equal(shownOf(played), 'home');
  assert.equal(backed(played), played, 'back at the start is where it is');
  assert.deepEqual(closed(opened(played, overlay)).overlays, []);
  assert.deepEqual(navigated(opened(played, overlay), 'pricing', null).overlays, [], 'going to a screen closes what was open over the one before');
});

test('a transition takes its time and easing from tokens where it names them, else what it says, else the defaults', () => {
  const tokens = checkedTokens({ motion: { fast: { $type: 'duration', $value: '150ms' }, slow: { $type: 'duration', $value: '0.5s' }, ease: { $type: 'cubicBezier', $value: [0.2, 0, 0, 1] } } }) as Tokens;
  assert.equal(msOf('{motion.fast}', tokens), 150);
  assert.equal(msOf('{motion.slow}', tokens), 500);
  assert.equal(msOf(800, tokens), 800);
  assert.equal(msOf('2s', null), 2000);
  assert.equal(msOf(undefined, null), 300);
  assert.equal(easingOf('{motion.ease}', tokens), 'cubic-bezier(0.2, 0, 0, 1)');
  assert.equal(easingOf([0.4, 0, 0.2, 1], null), 'cubic-bezier(0.4, 0, 0.2, 1)');
  assert.equal(easingOf('linear', null), 'linear');
  assert.equal(easingOf(undefined, null), 'ease-out');
});

test('back plays the way one came backwards: what moved in moves out the other way, and what pushed pushes back', () => {
  assert.deepEqual(reversed({ type: 'move-in', direction: 'left', duration: 200 }), { type: 'move-out', direction: 'right', duration: 200 });
  assert.deepEqual(reversed({ type: 'push', direction: 'up' }), { type: 'push', direction: 'down' });
  assert.deepEqual(reversed({ type: 'slide-out' }), { type: 'slide-in', direction: 'right' });
  assert.deepEqual(reversed({ type: 'dissolve' }), { type: 'dissolve' });
  assert.equal(reversed(null), null);
});

test('each transition moves the layers as it says, the one that goes out on top where it uncovers the other', () => {
  assert.deepEqual(layered('instant'), { was: null, comes: null, wasOnTop: false });
  assert.deepEqual(layered('dissolve').comes, [{ opacity: 0 }, { opacity: 1 }]);
  assert.deepEqual(layered('move-in', 'left').comes, [{ transform: 'translate(100%, 0%)' }, { transform: 'translate(0%, 0%)' }]);
  assert.deepEqual(layered('move-in', 'up').comes, [{ transform: 'translate(0%, 100%)' }, { transform: 'translate(0%, 0%)' }]);
  assert.equal(layered('move-out', 'left').wasOnTop, true);
  assert.deepEqual(layered('push', 'right').was, [{ transform: 'translate(0%, 0%)' }, { transform: 'translate(100%, 0%)' }]);
  assert.deepEqual(layered('slide-in', 'left').was, [{ transform: 'translate(0%, 0%)' }, { transform: 'translate(-30%, 0%)' }]);
  assert.equal(layered('smart').wasOnTop, true);
});

test('smart animate tweens a matched node from where and how it looked to where it is, less what moves it already', () => {
  const was = { box: { x: 10, y: 100, width: 100, height: 40 }, opacity: '1', background: 'rgb(255, 0, 0)', color: 'rgb(0, 0, 0)' };
  const now = { box: { x: 10, y: 400, width: 200, height: 40 }, opacity: '0.5', background: 'rgb(0, 0, 255)', color: 'rgb(0, 0, 0)' };
  const frames = tweened(was, now, null);
  assert.equal(frames[0]!.transform, 'translate(0px, -300px) scale(0.5, 1)');
  assert.equal(frames[0]!.backgroundColor, 'rgb(255, 0, 0)');
  assert.equal(frames[1]!.opacity, '0.5');
  const held = tweened(was, now, { was: { x: 0, y: 50, width: 0, height: 0 }, now: { x: 0, y: 250, width: 0, height: 0 } });
  assert.equal(held[0]!.transform, 'translate(0px, -100px) scale(0.5, 1)', 'its holder moved it 200 of the 300 already');
});

test('a press finds the nearest thing up from the element that answers it, and a key what is on it', () => {
  const bound = new Map(boundIn(screen.root, components).map((one) => [one.key, one]));
  assert.deepEqual(chainOf(['buy/label', 'buy', 'root'], bound, 'tap').map((one) => one.bound.key), ['buy/label']);
  assert.deepEqual(chainOf(['buy/label', 'buy', 'root'], bound, 'hover').map((one) => one.bound.key), ['buy']);
  assert.deepEqual(chainOf([...bound.keys()], bound, 'key', 'a').map((one) => one.interaction.do), ['scroll']);
  assert.deepEqual(chainOf([...bound.keys()], bound, 'key', 'b'), []);
});

test("a node's interactions are set as its own, or as an override inside an instance, and none taken away", () => {
  const added = withInteractions(screen, 'about', [back]);
  assert.deepEqual(interactionsAt(added, 'about'), [back]);
  const inner = withInteractions(screen, 'plan/open', [hover]);
  assert.deepEqual(interactionsAt(inner, 'plan/open'), [hover]);
  assert.deepEqual(interactionsAt(inner, 'plan/open/label'), [back], 'the other override kept');
  const none = withInteractions(withInteractions(screen, 'plan/open/label', []), 'about', []);
  assert.deepEqual(interactionsAt(none, 'about'), []);
  assert.equal('overrides' in ((none.root as { children: Record<string, Record<string, Json>>[] }).children[1]!.props ?? {}), false, 'an override with nothing left is gone');
});

test('a trigger or an action changed takes away what it does not take and gives what it needs', () => {
  const first = { screen: 'pricing', node: 'root', variant: 'Hover' };
  assert.deepEqual(changed(toPricing, 'on', 'after', first), { on: 'after', do: 'navigate', to: 'pricing', delay: 800 });
  assert.deepEqual(changed({ on: 'after', delay: 5, do: 'back' }, 'on', 'key', first), { on: 'key', do: 'back', key: 'Escape' });
  assert.deepEqual(changed({ ...toPricing, transition: { type: 'push' } }, 'do', 'swap', first), { on: 'tap', do: 'swap', variant: 'Hover' });
  assert.deepEqual(changed(back, 'do', 'overlay', first), { on: 'tap', do: 'overlay', to: 'pricing', transition: { type: 'dissolve' } });
  assert.deepEqual(changed(back, 'do', 'scroll', first), { on: 'tap', do: 'scroll', to: 'root' });
});
