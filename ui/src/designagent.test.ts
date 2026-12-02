import assert from 'node:assert/strict';
import { test } from 'node:test';
import { asking, changedNodes, fileOfFrame, frameOfFile, heldOf, makingFrames, makingNew, outlined, picked, readAsk, standing, verdict } from './designagent.ts';

const row = (data: Record<string, unknown>) => ({ id: 'shop-designs-1', data: { title: 'A sign-in flow', status: 'making', ...data } });

test('a node selected is told to the designer by its file and its path', () => {
  assert.equal(picked('sign-in', 'submit'), 'design/screens/sign-in.json#submit');
  assert.equal(picked('component:card', 'open/label'), 'design/components/card.json#open/label');
  assert.equal(fileOfFrame('home'), 'design/screens/home.json');
  assert.equal(frameOfFile('design/components/card.json'), 'component:card');
  assert.equal(frameOfFile('design/canvas.json'), null);
});

test('a request is new screens with no selection, and a change to what is selected with one', () => {
  assert.deepEqual(asking('  a sign-in flow ', null, 9), { words: 'a sign-in flow', selection: [], asked_at: 9 });
  assert.deepEqual(asking('denser', { screen: 'home', nodes: ['card', 'cta/label'] }, 9), {
    words: 'denser',
    selection: ['design/screens/home.json#card', 'design/screens/home.json#cta/label'],
    asked_at: 9,
  });
  assert.deepEqual(verdict('shop-designs-1', 'changes', ' Bigger '), { ask: 'shop-designs-1', verdict: 'changes', words: 'Bigger' });
  assert.deepEqual(verdict('shop-designs-1', 'accept', 'ignored'), { ask: 'shop-designs-1', verdict: 'accept' });
});

test('a card is read with its files, and files that do not read are none', () => {
  const files = JSON.stringify([{ path: 'design/screens/a.json', before: null, after: '{}' }, { path: 'x' }]);
  const ask = readAsk(row({ files, turns: 2, screens: ['a'], asked_at: 4 }));
  assert.deepEqual(ask.files, [{ path: 'design/screens/a.json', before: null, after: '{}' }]);
  assert.equal(ask.turns, 2);
  assert.equal(ask.askedAt, 4);
  assert.deepEqual(heldOf('{ not json'), []);
  assert.equal(readAsk(row({ status: 'nonsense' })).status, 'making');
});

test('the frames being made are those of cards being made, the first card naming one shown', () => {
  const one = readAsk({ id: 'a', data: { status: 'making', screens: ['home'] } });
  const two = readAsk({ id: 'b', data: { status: 'making', screens: ['home', 'cart'] } });
  const done = readAsk({ id: 'c', data: { status: 'review', screens: ['about'] } });
  const fresh = readAsk({ id: 'd', data: { status: 'making', screens: [] } });
  const frames = makingFrames([one, two, done, fresh]);
  assert.deepEqual([...frames.entries()].map(([frame, ask]) => [frame, ask.id]), [['home', 'a'], ['cart', 'b']]);
  assert.deepEqual(makingNew([one, done, fresh]).map((ask) => ask.id), ['d']);
});

test('where a card stands says who has it and what is happening', () => {
  assert.equal(standing(readAsk(row({ agent: 'shop-designer', stage: 'Asking the designer' }))), 'shop-designer is making it: Asking the designer');
  assert.equal(standing(readAsk(row({ stage: 'Asking again', turns: 2 }))), 'the designer is making it: Asking again (turn 2)');
  assert.equal(standing(readAsk(row({ status: 'rejected' }))), 'Rejected: nothing was written');
});

const screen = (children: unknown[]) => JSON.stringify({ name: 'home', device: 'phone', root: { id: 'root', kind: 'frame', children } });

test('what the designer changed is each node new or saying something else, and each gone', () => {
  const before = screen([
    { id: 'title', kind: 'text', props: { text: 'Hi' } },
    { id: 'lead', kind: 'text', props: { text: 'Lead' } },
    { id: 'foot', kind: 'text', props: { text: 'Foot' } },
  ]);
  const after = screen([
    { id: 'title', kind: 'text', props: { text: 'Hello' } },
    { id: 'lead', kind: 'text', props: { text: 'Lead' } },
    { id: 'cta', kind: 'instance', props: { component: 'button' } },
  ]);
  assert.deepEqual(changedNodes(before, after), { after: ['root', 'title', 'cta'], gone: ['foot'] });
  assert.deepEqual(changedNodes(null, screen([])), { after: ['root'], gone: [] }, 'a new screen is new throughout');
  assert.deepEqual(changedNodes(before, before), { after: [], gone: [] });
});

test('nodes changed are outlined where the page draws them, and nothing inside an instance is taken for them', () => {
  assert.equal(outlined([]), '');
  const rules = outlined(['cta', 'say"']);
  assert.ok(rules.includes('[data-node="cta"]:not([data-of]), [data-instance="cta"]'), rules);
  assert.ok(rules.includes('[data-node="say\\""]'), rules);
});
