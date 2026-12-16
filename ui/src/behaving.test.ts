import assert from 'node:assert/strict';
import { test } from 'node:test';
import { decidedAs, defaultSaid, paramsOf, saidOf, settingsShown, writtenSaid } from './behaving.ts';
import type { Meta } from './behaving.ts';

test('what a blueprint says of itself is said a part a label, leaving out what it says nothing of', () => {
  const said = saidOf({
    name: 'std/flags',
    version: '3',
    takes: [
      { name: 'project', kind: 'text', sentence: 'The project whose flags these are.' },
      { name: 'looks_at', kind: 'text', default: '09:00 UTC', sentence: 'When each day it looks.' },
      { name: 'seats', kind: 'number', default: 3 },
      { name: 'agent', kind: 'text', default: '' },
    ],
    hears: [
      { on: 'instance.active', scope: 'own' },
      { on: 'record.*', where: { project: 'shop', collection: 'flags' } },
      { at: '09:00 UTC' },
    ],
    does: ['rows.read', 'flag.set'],
    ends: ['done'],
    one_at_a_time: true,
  });
  assert.deepEqual(said, [
    {
      label: 'Takes',
      lines: ['project (text): The project whose flags these are.', 'looks_at (text, unless said 09:00 UTC): When each day it looks.', 'seats (number, unless said 3)', 'agent (text, empty unless said)'],
    },
    { label: 'Begun for', lines: ['instance.active (its own)', 'record.* where project shop, collection flags', 'each day at 09:00 UTC'] },
    { label: 'May do', lines: ['rows.read, flag.set'] },
    { label: 'Ends with', lines: ['done'] },
    { label: 'How it runs', lines: ['Its runs take turns, one after another.'] },
  ]);
});

test('a blueprint that says only its name and version has nothing more said of it', () => {
  assert.deepEqual(saidOf({ name: 'council', version: '4a1c' }), []);
});

test('a step says the action a blueprint decided it as, and a text step says none', () => {
  assert.equal(decidedAs({ decided: { do: 'agent.task' } }), 'agent.task');
  assert.equal(decidedAs({ decided: null }), '');
  assert.equal(decidedAs({}), '');
});

test("a setting's default reads as a value, and one with none must be given", () => {
  assert.equal(defaultSaid(undefined), null);
  assert.equal(defaultSaid(null), null);
  assert.equal(defaultSaid(''), 'empty');
  assert.equal(defaultSaid(1), '1');
  assert.equal(defaultSaid(false), 'false');
  assert.equal(defaultSaid('edit'), 'edit');
  assert.equal(defaultSaid([]), 'none');
  assert.equal(defaultSaid(['a', 'b']), 'a, b');
  assert.equal(defaultSaid({}), 'none');
});

test('a blueprint page shows the settings that must be given and the first of the rest, the others under More settings, all held to what is typed', () => {
  const takes = ['a', 'b', 'c', 'd', 'e', 'f', 'g'].map((name, at) => ({ name, kind: 'text', default: at === 5 ? undefined : '', sentence: `Setting ${name}.` }));
  const shown = settingsShown(takes);
  assert.deepEqual(shown.first.map((one) => one.name), ['a', 'b', 'c', 'd', 'f'], 'f must be given, so it is among the first, in its place');
  assert.deepEqual(shown.more.map((one) => one.name), ['e', 'g']);
  assert.deepEqual(settingsShown(takes, 'g.').more.map((one) => one.name), ['g']);
  assert.deepEqual(settingsShown(takes, 'g.').first, []);
  assert.deepEqual(settingsShown(takes.slice(0, 3)).more, []);
});

test('what a blueprint is written in is said with what it means for changing it', () => {
  assert.match(writtenSaid('rust'), /^Written in Rust/);
  assert.match(writtenSaid('javascript'), /^Written in JavaScript, which you may change/);
  assert.equal(writtenSaid(undefined), '');
});

test('what a process hears is said as its settings filled it, a hole never shown, and what could not be filled said plainly', () => {
  const meta = (hears: Meta['hears']): Meta => ({ name: 'std/fill', version: '1', hears });
  const begun = (one: Meta) => saidOf(one).find((part) => part.label === 'Begun for')?.lines;
  // Filled by the daemon from the process's own settings (`runs::holes::hears_filled`).
  assert.deepEqual(begun(meta([{ on: 'build.ran' }])), ['build.ran']);
  // On a blueprint's own page, where nothing fills it: in words.
  assert.deepEqual(begun(meta([{ on: '${params.topic}' }])), ['the event its topic setting names']);
  assert.deepEqual(begun(meta([{ at: '${params.at}', where: { table: '${params.table}' } }])), ['each day at the time its at setting names where table the value its table setting names']);
  assert.deepEqual(begun(meta([{ on: 'row.${params.kind}' }])), ['the event worked out from its settings']);
  assert.deepEqual(begun(meta([{ on: '${params.missing}', unfilled: 'its `on` names a setting this process is not given' }])), [
    'What it hears cannot be worked out: its on names a setting this process is not given',
  ]);
});

test('a setting its blueprint says words for is asked in them, and one it says none for by its name alone', () => {
  const params = paramsOf([
    { name: 'needed', kind: 'number', default: 0, label: 'How many must approve', sentence: 'Of a verdict.' },
    { name: 'scale', kind: 'number', default: 10 },
  ]);
  const [needed, plain] = [params[0]!, params[1]!];
  assert.equal(needed.label, 'How many must approve');
  assert.equal(needed.name, 'needed');
  assert.equal(needed.type, 'number');
  assert.equal('label' in plain, false);
});
