import assert from 'node:assert/strict';
import { test } from 'node:test';
import { behind, fieldsOf, permissionWords, planWords, processKey, typeNamed, typeOf } from './typesof.ts';
import type { KeptType, TypePlan } from './typesof.ts';

const experiment: KeptType = { name: 'experiment', version: 3, fields: { title: { type: 'text', required: true }, result: { type: 'choice' } } };

test('an owner that is a type is read as the type, and one that is an instance or none as no type', () => {
  assert.equal(typeOf('type:experiment'), 'experiment');
  assert.equal(typeOf('in_1m7qfzbgtp98vz92'), null);
  assert.equal(typeOf('type:'), null);
  assert.equal(typeOf(null), null);
  assert.equal(processKey('experiment'), 'type.experiment');
});

test('a table of a type is behind where the type is kept at a later version, and never where it is of no type', () => {
  assert.deepEqual(behind({ owner: 'type:experiment', type_version: 2 }, [experiment]), { from: 2, to: 3 });
  assert.equal(behind({ owner: 'type:experiment', type_version: 3 }, [experiment]), null);
  assert.equal(behind({ owner: 'type:other', type_version: 1 }, [experiment]), null);
  assert.equal(behind({ owner: 'in_1m7qfzbgtp98vz92' }, [experiment]), null);
  assert.equal(behind({ owner: 'type:experiment', type_version: 1 }, null), null);
});

test('what using or updating comes to is said a line each, the fields and what keeps it', () => {
  const plan: TypePlan = { group: 'research', type: 'experiment', table: 'experiment', made: false, version: { from: 1, to: 2 }, fields: { added: ['notes'], hidden: [] }, blueprint: { from: 'keeper@1', to: 'keeper@2' } };
  assert.deepEqual(planWords(plan), ["research's table experiment goes from version 1 of its type to 2.", 'Fields added: notes. Hidden: none.', 'What keeps it goes from keeper@1 to keeper@2, run as you.']);
  const made = { ...plan, made: true, version: { from: null, to: 1 }, fields: { added: ['title'], hidden: [] }, blueprint: { from: null, to: null } };
  assert.deepEqual(planWords(made), ['research is given the table experiment, of the type experiment version 1.', 'Fields added: title. Hidden: none.', 'Nothing keeps it.']);
  assert.equal(planWords({ ...plan, blueprint: { from: 'keeper@1', to: null } })[2], 'What kept it (keeper@1) is stopped.');
  assert.equal(planWords(made, 'Research')[0], 'Research is given the table experiment, of the type experiment version 1.');
});

test('a type saved from a table is called by a slug, as the daemon will have it', () => {
  assert.deepEqual(typeNamed('Field trial'), { name: 'field-trial' });
  assert.ok('wrong' in typeNamed('!!'));
  assert.deepEqual(fieldsOf(experiment), [
    { name: 'title', kind: 'text', required: true },
    { name: 'result', kind: 'choice', required: false },
  ]);
});

test('a plan says what reading, changing and steering a table take where it changes, and that stopping steering takes admin (card 907, K1)', () => {
  const none = { from: null, to: null };
  assert.deepEqual(permissionWords(undefined), []);
  assert.deepEqual(permissionWords({ takes: none, reads: none, steers: { ...none, takes_admin: false } }), []);
  assert.deepEqual(permissionWords({ takes: { from: null, to: 'board:write' }, reads: { from: null, to: 'admin' }, steers: { from: null, to: 'levels', takes_admin: false } }), [
    'Reading its records takes admin: it is kept private.',
    'Changing its records takes board:write.',
    'Its records steer those of levels.',
  ]);
  assert.deepEqual(permissionWords({ takes: { from: 'board:write', to: 'admin' }, reads: { from: 'admin', to: null }, steers: { from: 'levels', to: null, takes_admin: true } }), [
    'Reading its records took admin, and takes nothing more of its own.',
    'Changing its records takes admin, not board:write.',
    'Its records steer those of levels no more, which takes admin.',
  ]);
});
