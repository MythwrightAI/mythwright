import assert from 'node:assert/strict';
import { test } from 'node:test';
import { forgotPlace, placesOf, placeTo } from './placeskept.ts';
import type { Places } from './placeskept.ts';
import type { Known } from './tabskept.ts';
import type { Tab } from './tab.ts';

const HOME: Tab = { kind: 'home' };
const channel = (id: string): Tab => ({ kind: 'channel', id });
const board = (project: string): Tab => ({ kind: 'board', project });
const known: Known = { projects: ['shop', 'lifeos'], channels: ['general', 'lifeos'] };
const there = ['ada', 'lifeos'];

test('switching to a workspace with no place kept shows its start, and keeps what showed as the place of the one left', () => {
  const next = placeTo({}, channel('general'), 'ada', 'lifeos', there, known);
  assert.deepEqual(next.show, HOME);
  assert.deepEqual(next.places, { ada: channel('general'), lifeos: HOME });
});

test('switching back shows the last place of the workspace switched to', () => {
  const places: Places = { ada: channel('general'), lifeos: HOME };
  const next = placeTo(places, channel('lifeos'), 'lifeos', 'ada', there, known);
  assert.deepEqual(next.show, channel('general'));
  assert.deepEqual(next.places, { ada: channel('general'), lifeos: channel('lifeos') });
});

test('a last place whose thing is gone is not shown: the start is', () => {
  const places: Places = { lifeos: channel('removed') };
  assert.deepEqual(placeTo(places, channel('general'), 'ada', 'lifeos', there, known).show, HOME);
  const forgotten: Places = { lifeos: board('gone') };
  assert.deepEqual(placeTo(forgotten, channel('general'), 'ada', 'lifeos', there, known).show, HOME);
});

test('what was not read says nothing of what is gone, and the place is shown', () => {
  const places: Places = { lifeos: channel('later') };
  assert.deepEqual(placeTo(places, HOME, 'ada', 'lifeos', there, { projects: null, channels: null }).show, channel('later'));
});

test('nothing is shown again where the last place of the workspace switched to is what shows', () => {
  const places: Places = { lifeos: channel('lifeos') };
  const next = placeTo(places, channel('lifeos'), 'ada', 'lifeos', there, known);
  assert.equal(next.show, null);
  assert.deepEqual(next.places, { ada: channel('lifeos'), lifeos: channel('lifeos') });
});

test('a panel of no workspace so far, or of the same one, leaves what shows as that workspace\'s place', () => {
  assert.deepEqual(placeTo({}, channel('general'), null, 'ada', there, known), { places: { ada: channel('general') }, show: null });
  assert.deepEqual(placeTo({ ada: HOME }, channel('general'), 'ada', 'ada', there, known), { places: { ada: channel('general') }, show: null });
  assert.deepEqual(placeTo({}, undefined, null, 'ada', there, known), { places: {}, show: null });
});

test('the places of workspaces taken away are forgotten, and what showed in one is kept under none', () => {
  const places: Places = { gone: channel('general'), lifeos: channel('lifeos') };
  const next = placeTo(places, board('shop'), 'gone', 'lifeos', there, known);
  assert.deepEqual(next.show, channel('lifeos'));
  assert.deepEqual(next.places, { lifeos: channel('lifeos') });
});

test('what a browser kept is read, leaving out what is no place, and a place that became another page is that page', () => {
  const saved = JSON.stringify({ ada: channel('general'), lifeos: { kind: 'fleet' }, odd: 'no', none: null, old: { kind: 'agents' } });
  assert.deepEqual(placesOf(saved), { ada: channel('general'), old: { kind: 'members', at: 'agents' } });
  assert.deepEqual(placesOf('not json'), {});
  assert.deepEqual(placesOf('[1]'), {});
  assert.deepEqual(placesOf(null), {});
});

test('a place whose thing is gone is forgotten wherever it is kept, and nothing changes where none was', () => {
  const places: Places = { ada: channel('general'), lifeos: channel('lifeos') };
  assert.deepEqual(forgotPlace(places, 'channel:general'), { lifeos: channel('lifeos') });
  assert.equal(forgotPlace(places, 'channel:other'), places);
});
