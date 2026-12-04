import assert from 'node:assert/strict';
import { test } from 'node:test';
import { receivedOf, wasCut } from './received.ts';

const run = { event: { topic: 'build.ran', data: { title: 'build cli', secs: 201 } }, kept_from: false };

test('a step that ended keeps what it was handed, and the first step also what set the run off', () => {
  const step = { decided: { do: 'fill.shape', with: { contract: 'build-times', data: { title: 'build cli' } } } };
  const first = receivedOf(step, run, true);
  assert.equal(first.kept, 'whole');
  assert.deepEqual(first.handed, { contract: 'build-times', data: { title: 'build cli' } });
  assert.deepEqual(first.heard, { topic: 'build.ran', data: { title: 'build cli', secs: 201 } });
  assert.equal(receivedOf(step, run, false).heard, null, 'only the first step is handed what set the run off');
});

test('what was cut says so, and the list a step was done for is among what it was handed', () => {
  const step = { decided: { do: 'emit', with: { topic: 'x', big: '… cut: 40002 bytes' }, each: [1, 2] } };
  const said = receivedOf(step, { event: null }, true);
  assert.equal(said.kept, 'cut');
  assert.deepEqual(said.handed, { topic: 'x', big: '… cut: 40002 bytes', each: [1, 2] });
  assert.equal(said.heard, null, 'a run nothing set off heard nothing');
  assert.match(said.said, /cut/);
});

test('a step that ended before what it was handed was kept says so, and a kept run says nothing of it', () => {
  assert.equal(receivedOf({ decided: { do: 'record.add' } }, run, false).kept, 'not kept');
  assert.equal(receivedOf({ decided: null }, run, false).kept, 'not kept');
  const kept = receivedOf({ decided: { do: 'record.add' } }, { ...run, kept_from: true }, true);
  assert.deepEqual([kept.kept, kept.handed, kept.heard], ['kept from', null, null]);
});

test('only the text a value too large to keep was made reads as cut', () => {
  assert.ok(wasCut('… cut: 12 bytes'));
  for (const not of ['cut: 12 bytes', '… cut: 12', 12, null]) assert.ok(!wasCut(not), String(not));
});
