import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Instance } from './api.ts';
import type { Done } from './botdone.ts';
import { againCommand, conductedLine, conductorActor, conductorsOf, decidedSaid, doneBy, everyProjectRuns, isConductor, placeOfActor, rooted, underOf } from './conductors.ts';

const process = (id: string, more: Partial<Instance> = {}): Instance => ({
  id,
  blueprint: 'std/fill@3',
  revision: 'r',
  params: {},
  state: {},
  status: 'active',
  parent: null,
  key: id,
  target: null,
  project: 'shop',
  labels: [],
  holds: [],
  error: null,
  created: 1,
  updated: 1,
  ...more,
});

const factory = process('in_f', { blueprint: 'std/conductor@2', key: 'conductor', project: null, labels: ['conductor'] });
const shop = process('in_cs', { blueprint: 'std/conductor@2', key: 'conductor', project: 'shop', supervisor: 'in_f', labels: ['conductor'] });
const yard = process('in_cy', { blueprint: 'std/conductor@2', key: 'conductor', project: 'yard', supervisor: 'in_f', labels: ['conductor'] });
const fill = process('in_fill', { supervisor: 'in_cs', labels: ['pipeline'] });
const child = process('in_child', { blueprint: 'std/run', parent: 'in_fill' });
const nobodys = process('in_none', { blueprint: 'std/clock', project: null, supervisor: 'in_f' });
const unlooked = process('in_loose', { blueprint: 'std/old' });

const tree = (all: Instance[]) => rooted(all).map(({ instance, depth }) => `${'  '.repeat(depth)}${instance.id}`);

test('the tree is rooted at the factory’s conductor: the projects’ conductors and what is of no project under it, what each looks after under that, and what each started under that', () => {
  assert.deepEqual(tree([fill, child, unlooked, nobodys, yard, shop, factory]), ['in_f', '  in_cy', '  in_cs', '    in_fill', '      in_child', '    in_loose', '  in_none']);
});

test('narrowed to a project, its conductor is the root, and what nothing looks after is under it all the same', () => {
  assert.deepEqual(tree([fill, child, unlooked, shop]), ['in_cs', '  in_fill', '    in_child', '  in_loose']);
  assert.equal(underOf([fill, unlooked, shop]).get('in_loose'), 'in_cs');
});

test('what started a process stands over what looks after it, and what is not listed is passed by', () => {
  const both = process('in_b', { parent: 'in_fill', supervisor: 'in_cs' });
  assert.equal(underOf([both, fill, shop]).get('in_b'), 'in_fill');
  assert.equal(underOf([both, shop]).get('in_b'), 'in_cs');
  assert.equal(underOf([both]).get('in_b'), null);
});

test('of several conductors of a place the live one is its conductor, else the one last changed', () => {
  const old = { ...shop, id: 'in_old', status: 'failed' as const, updated: 9 };
  assert.equal(conductorsOf([old, shop]).get('shop')?.id, 'in_cs');
  assert.equal(conductorsOf([old, { ...shop, status: 'stopped', updated: 2 }]).get('shop')?.id, 'in_old');
  assert.deepEqual(tree([old, shop, fill, factory]), ['in_f', '  in_old', '  in_cs', '    in_fill']);
});

test('nothing listed is lost where what it is under loops', () => {
  const a = process('in_a', { parent: 'in_b' });
  const b = process('in_b', { parent: 'in_a' });
  assert.deepEqual(tree([a, b]).map((line) => line.trim()).sort(), ['in_a', 'in_b']);
});

test('a conductor is known by its blueprint or its label, and acts as the conductor of its place', () => {
  assert.equal(isConductor(shop), true);
  assert.equal(isConductor(process('x', { blueprint: 'mine', labels: ['conductor'] })), true);
  assert.equal(isConductor(fill), false);
  assert.equal(isConductor({ blueprint: 'std/fill', labels: { experiment: 'a' } }), false, 'a mapping from a daemon before is no label');
  assert.equal(conductorActor('shop'), 'conductor:shop');
  assert.equal(conductorActor(null), 'conductor:@');
  assert.equal(placeOfActor('conductor:@'), '@');
  assert.equal(placeOfActor('conductor:shop'), 'shop');
  assert.equal(placeOfActor('bot:tidy'), null);
});

test('what was decided of a failure is said in words', () => {
  const failed = (more: Partial<Instance>) => process('in_x', { status: 'failed', supervisor: 'in_cs', ...more });
  assert.equal(decidedSaid(failed({ decided: 'told' })), 'failed; told');
  assert.equal(decidedSaid(failed({ decided: 'nothing' })), 'failed on its first run');
  assert.equal(decidedSaid(failed({ decided: 'nothing' }), [failed({ decided: 'nothing' }), process('in_y', { key: 'in_x', created: 5 })]), 'failed; a newer one stands in its place');
  assert.equal(decidedSaid(failed({ decided: 'nothing' }), [process('in_y', { key: 'in_x', project: 'yard', created: 5 })]), 'failed on its first run', 'of another project is no newer one');
  assert.equal(decidedSaid(failed({})), 'failed; not decided yet');
  assert.equal(decidedSaid(failed({ supervisor: null })), 'failed before it was looked after');
  assert.equal(decidedSaid(failed({ parent: 'in_fill' })), null, 'a child is what started it’s to look after');
  assert.equal(decidedSaid(process('in_x', { decided: 'told' })), null, 'nothing of one that did not fail');
  assert.equal(againCommand('in_x'), 'mw apply --process in_x');
});

test('what a conductor did lately is what the bot did of its project, and the factory’s what it did of none', () => {
  const lines: Done[] = [
    { kind: 'record', ts: 1, said: 'a', via: null, record: 'r1', project: 'shop' },
    { kind: 'record', ts: 2, said: 'b', via: null, record: 'r2', project: 'yard' },
    { kind: 'said', ts: 3, said: 'c', via: null, channel: 'ch_shop' },
    { kind: 'said', ts: 4, said: 'd', via: null, channel: 'ch_general' },
    { kind: 'said', ts: 5, said: 'e', via: null, channel: 'ch_unknown' },
    { kind: 'record', ts: 6, said: 'f', via: null, record: 'r3', project: '@' },
  ];
  const channelOf = (id: string) => ({ ch_shop: 'shop', ch_general: null })[id];
  assert.deepEqual(doneBy(lines, 'shop', channelOf).map((line) => line.said), ['a', 'c']);
  assert.deepEqual(doneBy(lines, '@', channelOf).map((line) => line.said), ['d', 'f']);
});

test('what a conductor did is a line of the Log in words, each process by its id', () => {
  const called = (place: string) => (place === '@' ? 'conductor' : `${place} conductor`);
  assert.deepEqual(conductedLine({ topic: 'process.adopted', data: { process: 'in_1', conductor: 'in_cs', project: 'shop' } }, called), { what: 'Looked after', more: 'shop conductor looks after in_1 from now.' });
  assert.deepEqual(conductedLine({ topic: 'process.told', data: { process: 'in_1', conductor: 'in_cs', project: 'shop' } }, called)?.what, 'A failure told');
  assert.deepEqual(conductedLine({ topic: 'process.unsaid', data: { process: 'in_1', project: 'shop', why: 'the conductor of `shop` is no member of #shop.' } }, called), { what: "A failure's word owed", more: "in_1 failed, and shop conductor could not say so in its project's channel, so it is owed: the conductor of `shop` is no member of #shop." });
  assert.match(conductedLine({ topic: 'process.let_be', data: { process: 'in_1', project: null } }, called)?.more ?? '', /^in_1 failed, and conductor did nothing more/);
  assert.deepEqual(conductedLine({ topic: 'process.taken_over', data: { process: 'in_1', conductor: 'in_cs', was: 'in_0', project: 'shop' } }, called)?.more, 'shop conductor looks after in_1 from now, in the place of in_0.');
  assert.deepEqual(conductedLine({ topic: 'instance.labelled', data: { labels: ['pipeline', 'nightly'], added: ['nightly'], removed: [] }, source: { instance: 'in_1', actor: 'user:ada' } }, called, () => 'Ada'), { what: 'Labelled', more: 'in_1: added nightly, by Ada.' });
  assert.deepEqual(conductedLine({ topic: 'instance.labelled', data: { added: [], removed: ['pipeline'] }, source: { instance: 'in_1' } }, called)?.more, 'in_1: removed pipeline.');
  assert.equal(conductedLine({ topic: 'system.started', data: {} }, called), null);
});

test('what every project runs of its own is its conductor and what keeps its runs, and nothing a person applied', () => {
  assert.equal(everyProjectRuns('std/conductor'), true);
  assert.equal(everyProjectRuns('std/runs-kept'), true);
  assert.equal(everyProjectRuns('std/bot'), false);
  assert.equal(everyProjectRuns('greeter'), false);
});
