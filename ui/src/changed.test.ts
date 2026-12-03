import assert from 'node:assert/strict';
import { test } from 'node:test';
import { changesOf, goneSaid, markOf, mayChange } from './changed.ts';

const at = Date.UTC(2026, 0, 2, 3, 4);
const edited = { kind: 'edited', by: 'user:ada', who: 'Ada', at };
const redacted = { kind: 'redacted', by: 'user:adam', who: 'Adam', at, note: 'a key' };
const deleted = { kind: 'deleted', by: 'user:adam', who: 'Adam', at };

test('a comment its author edited says so, and one somebody else changed says by whom, whatever its author did after', () => {
  assert.equal(markOf({ changes: [], deleted: false }), null);
  assert.equal(markOf({ changes: changesOf([edited]), deleted: false })?.says, 'edited');
  assert.equal(markOf({ changes: changesOf([edited, redacted]), deleted: false })?.says, 'edited by Adam');
  const after = markOf({ changes: changesOf([redacted, edited]), deleted: false });
  assert.equal(after?.says, 'edited by Adam');
  assert.ok(after?.more.endsWith(': a key'), after?.more);
});

test('the place of a deleted comment says who deleted it, and why where they said', () => {
  assert.equal(goneSaid({ changes: changesOf([edited]), deleted: false }), null);
  assert.ok(goneSaid({ changes: changesOf([deleted]), deleted: true })?.startsWith('Deleted by Adam, '));
  assert.ok(goneSaid({ changes: changesOf([{ ...deleted, note: 'it leaked' }]), deleted: true })?.endsWith(': it leaked'));
  assert.equal(markOf({ changes: changesOf([deleted]), deleted: true }), null, 'it says nothing more beside it');
});

test('its author edits it, whoever manages the factory removes it, and neither of one deleted or a blueprint\'s', () => {
  const of = { actor: 'user:ada', through: false, deleted: false };
  const admin = ['admin', 'elevated:erase'];
  assert.deepEqual(mayChange(of, 'user:ada', ['records']), { edit: true, remove: false });
  assert.deepEqual(mayChange(of, 'user:nell', ['records']), { edit: false, remove: false });
  assert.deepEqual(mayChange({ ...of, actor: 'agent:scout' }, 'user:adam', admin), { edit: false, remove: true });
  assert.deepEqual(mayChange(of, 'user:adam', ['admin']), { edit: false, remove: false }, 'erasing is held once elevated');
  assert.deepEqual(mayChange({ ...of, through: true }, 'user:ada', []), { edit: false, remove: false });
  assert.deepEqual(mayChange({ ...of, deleted: true }, 'user:ada', admin), { edit: false, remove: false });
  assert.deepEqual(mayChange({ ...of, actor: 'agent:scout' }, 'agent:scout', admin), { edit: false, remove: false }, 'no agent does either');
});

test('what a line keeps that is no change is left out', () => {
  assert.deepEqual(changesOf(undefined), []);
  assert.deepEqual(changesOf([null, { kind: 'other' }, { ...edited, note: '' }]), [edited]);
});
